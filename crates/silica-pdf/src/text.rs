//! Page text for find: a `Device` that keeps the unicode of every glyph run and
//! assembles it in content order, with a space on a gap along the run's own
//! advance direction and a newline on a move across it.

use hayro::hayro_interpret::font::{Glyph, GlyphRun};
use hayro::hayro_interpret::hayro_cmap::BfString;
use hayro::hayro_interpret::hayro_syntax::page::Page;
use hayro::hayro_interpret::util::TransformExt;
use hayro::hayro_interpret::{
    interpret_page, BlendMode, ClipPath, Context, Device, DrawMode, DrawProps, Image,
    ImageDrawProps, InterpreterCache, InterpreterSettings, SoftMask,
};
use hayro::kurbo::{BezPath, Point, Rect};

/// A glyph's text with its bounding box on the displayed page, in points.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfGlyph {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// A glyph's text with where it sits on the displayed page, in points.
struct Placed {
    text: String,
    x: f64,
    /// The glyph's right edge, from its advance; the origin plus half a size
    /// when the font has no advance for it.
    right: f64,
    y: f64,
    /// The y of the advance's endpoint: with `right`, the direction the run
    /// moves in, which on a rotated page is not horizontal.
    ey: f64,
    /// The font size on the page, a yardstick for gaps.
    size: f64,
}

#[derive(Default)]
struct TextDevice {
    glyphs: Vec<Placed>,
}

impl<'a> Device<'a> for TextDevice {
    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(&mut self, _: f32, _: Option<SoftMask<'a>>, _: BlendMode) {}
    fn draw_image(&mut self, _: Image<'a, '_>, _: ImageDrawProps<'a>) {}
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}

    fn draw_glyph_run(&mut self, run: &GlyphRun<'_, 'a>, props: DrawProps<'a>, _: &DrawMode) {
        for glyph in run.glyphs() {
            let Some(unicode) = glyph.as_unicode() else {
                continue;
            };
            let text = match unicode {
                BfString::Char(c) => c.to_string(),
                BfString::String(s) => s,
            };
            // * The glyph transform maps 1000-unit glyph space to the page, so
            // * its scale is the font size over 1000.
            let to_page = props.transform * glyph.transform();
            let origin = to_page * Point::ZERO;
            let size = (to_page.determinant().abs().sqrt() * 1000.0).max(0.1);
            let advance = match &**glyph {
                Glyph::Outline(outline) => outline.advance_width().map(f64::from),
                Glyph::Type3(_) => None,
            };
            let endpoint = match advance {
                Some(advance) => to_page * Point::new(advance, 0.0),
                None => Point::new(origin.x + size / 2.0, origin.y),
            };
            self.glyphs.push(Placed {
                text,
                x: origin.x,
                right: endpoint.x,
                y: origin.y,
                ey: endpoint.y,
                size,
            });
        }
    }
}

pub(crate) fn page_glyphs(page: &Page<'_>, settings: &InterpreterSettings) -> Vec<PdfGlyph> {
    let (width, height) = page.render_dimensions();
    let transform = page.initial_transform(true).to_kurbo();
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        transform,
        Rect::new(0.0, 0.0, width as f64, height as f64),
        &cache,
        page.xref(),
        settings.clone(),
    );
    let mut device = TextDevice::default();
    interpret_page(page, &mut context, &mut device);
    device
        .glyphs
        .into_iter()
        .map(|g| {
            let width = ((g.right - g.x).abs() as f32).max(g.size as f32 * 0.2);
            let height = (g.size as f32).max(1.0);
            let y = (g.y as f32 - height * 0.8).max(0.0);
            PdfGlyph {
                text: g.text,
                x: g.x as f32,
                y,
                width,
                height,
            }
        })
        .collect()
}

pub(crate) fn page_text(page: &Page<'_>, settings: &InterpreterSettings) -> String {
    let (width, height) = page.render_dimensions();
    let transform = page.initial_transform(true).to_kurbo();
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        transform,
        Rect::new(0.0, 0.0, width as f64, height as f64),
        &cache,
        page.xref(),
        settings.clone(),
    );
    let mut device = TextDevice::default();
    interpret_page(page, &mut context, &mut device);
    assemble(&device.glyphs)
}

fn assemble(glyphs: &[Placed]) -> String {
    let mut out = String::new();
    let mut previous: Option<&Placed> = None;
    for glyph in glyphs {
        if let Some(last) = previous {
            let size = last.size.max(glyph.size);
            // * The pair is judged along the previous glyph's own advance
            //   direction: on a rotated page the run steps along y and the
            //   next line differs in x, the mirror of an upright page. With
            //   no advance to read (Type3) the judgement stays horizontal.
            let (ax, ay) = (last.right - last.x, last.ey - last.y);
            let len = (ax * ax + ay * ay).sqrt();
            let (dx, dy) = (glyph.x - last.x, glyph.y - last.y);
            let moved_line = if len > 0.01 {
                let along = (dx * ax + dy * ay) / len;
                let perp = (dy * ax - dx * ay) / len;
                along < -size || perp.abs() > size * 0.5
            } else {
                dy.abs() > size * 0.5 || dx < -size
            };
            if moved_line {
                trim_trailing_space(&mut out);
                out.push('\n');
            } else {
                let gap = if len > 0.01 {
                    ((glyph.x - last.right) * ax + (glyph.y - last.ey) * ay) / len
                } else {
                    glyph.x - last.right
                };
                if gap > size * 0.15 && !ends_with_space(&out) {
                    out.push(' ');
                }
            }
        }
        if glyph.text.chars().all(char::is_whitespace) {
            if !ends_with_space(&out) && !out.is_empty() {
                out.push(' ');
            }
        } else {
            out.push_str(&glyph.text);
        }
        previous = Some(glyph);
    }
    trim_trailing_space(&mut out);
    out
}

fn ends_with_space(s: &str) -> bool {
    s.ends_with([' ', '\n'])
}

fn trim_trailing_space(s: &mut String) {
    while s.ends_with(' ') {
        s.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::{assemble, Placed};

    fn glyph(text: &str, x: f64, y: f64) -> Placed {
        Placed {
            text: text.to_string(),
            x,
            right: x + 5.0,
            y,
            ey: y,
            size: 10.0,
        }
    }

    /// A glyph whose advance points along +y, as on a page displayed after a
    /// `/Rotate 90`: the run climbs the displayed page, lines differ in x.
    fn vglyph(text: &str, x: f64, y: f64) -> Placed {
        Placed {
            text: text.to_string(),
            x,
            right: x,
            y,
            ey: y + 5.0,
            size: 10.0,
        }
    }

    #[test]
    fn spaces_on_gaps_and_newlines_on_moves() {
        let glyphs = vec![
            glyph("H", 0.0, 100.0),
            glyph("i", 5.0, 100.0),
            glyph("t", 14.0, 100.0),
            glyph("o", 19.0, 100.0),
            glyph("y", 0.0, 112.0),
            glyph("o", 5.0, 112.0),
            glyph("u", 10.0, 112.0),
        ];
        assert_eq!(assemble(&glyphs), "Hi to\nyou");
    }

    #[test]
    fn explicit_space_glyphs_collapse() {
        let glyphs = vec![
            glyph("a", 0.0, 0.0),
            glyph(" ", 5.0, 0.0),
            glyph("b", 12.0, 0.0),
            glyph(" ", 17.0, 0.0),
        ];
        assert_eq!(assemble(&glyphs), "a b");
    }

    #[test]
    fn empty_page() {
        assert_eq!(assemble(&[]), "");
    }

    #[test]
    fn a_run_that_advances_along_y_stays_one_line() {
        // * The steps here (5 at a 10 size) cross the old fixed y threshold
        //   of half a size, which chopped rotated text into fragments.
        let glyphs = vec![
            vglyph("r", 60.0, 8.0),
            vglyph("o", 60.0, 13.0),
            vglyph("t", 60.0, 18.0),
            vglyph("a", 60.0, 23.0),
        ];
        assert_eq!(assemble(&glyphs), "rota");
    }

    #[test]
    fn vertical_runs_separate_lines_in_x() {
        let glyphs = vec![
            vglyph("u", 60.0, 0.0),
            vglyph("p", 60.0, 6.0),
            vglyph("d", 74.0, 0.0),
            vglyph("n", 74.0, 6.0),
        ];
        assert_eq!(assemble(&glyphs), "up\ndn");
    }

    #[test]
    fn a_space_opens_on_a_gap_along_the_y_run() {
        let glyphs = vec![
            vglyph("h", 60.0, 0.0),
            vglyph("i", 60.0, 5.0),
            vglyph("!", 60.0, 15.0),
        ];
        assert_eq!(assemble(&glyphs), "hi !");
    }
}
