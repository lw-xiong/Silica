//! Synthetic vault generator, shared by the `silica-bench` binary and the
//! benchmarks under `benches/`.
//!
//! The notes have a realistic structure: folders, frontmatter, headings,
//! wikilinks of every form, tags, callouts, code fences, block ids, embeds of
//! attachments, duplicate basenames. The output is a pure function of the note
//! count and the seed, so numbers are comparable between machines and commits.

use rayon::prelude::*;
use std::fmt::Write as _;

/// One generated note: its vault-relative path and its Markdown source.
pub struct Note {
    pub path: String,
    pub body: String,
}

/// A generated vault, held in memory.
pub struct SyntheticVault {
    pub notes: Vec<Note>,
    /// How many attachments the notes embed, at [`attachment_path`].
    pub attachments: usize,
}

impl SyntheticVault {
    /// Every vault-relative path, notes then attachments.
    pub fn paths(&self) -> impl Iterator<Item = String> + '_ {
        self.notes
            .iter()
            .map(|n| n.path.clone())
            .chain((0..self.attachments).map(attachment_path))
    }
}

/// The vault-relative path of attachment `i`.
pub fn attachment_path(i: usize) -> String {
    format!("Attachments/img-{i}.png")
}

/// Generates `notes` notes from `seed`.
pub fn synthetic_vault(notes: usize, seed: u64) -> SyntheticVault {
    let mut rng = Rng::new(seed);
    let plans = plan_notes(&mut rng, notes);
    let attachments = (notes / 10).max(1);

    // * Content generation is sequential so the output is a pure function of the seed.
    let mut rngs = Vec::with_capacity(plans.len());
    for _ in 0..plans.len() {
        rngs.push(rng.next());
    }
    let bodies: Vec<String> = plans
        .par_iter()
        .enumerate()
        .map(|(i, _)| {
            let mut r = Rng::new(rngs[i]);
            note_body(&mut r, &plans, i, attachments)
        })
        .collect();

    SyntheticVault {
        notes: plans
            .into_iter()
            .zip(bodies)
            .map(|(p, body)| Note { path: p.path, body })
            .collect(),
        attachments,
    }
}

/// xorshift64*: small, deterministic, good enough for shaping test data.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }

    fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + self.below(hi - lo + 1)
    }

    fn chance(&mut self, percent: u64) -> bool {
        self.next() % 100 < percent
    }

    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

const WORDS: &[&str] = &[
    "vault",
    "note",
    "graph",
    "link",
    "heading",
    "block",
    "canvas",
    "base",
    "plugin",
    "theme",
    "editor",
    "preview",
    "search",
    "backlink",
    "outline",
    "tag",
    "alias",
    "property",
    "daily",
    "template",
    "folder",
    "file",
    "sync",
    "publish",
    "render",
    "parser",
    "cache",
    "index",
    "query",
    "filter",
    "sort",
    "table",
    "card",
    "list",
    "kanban",
    "embed",
    "image",
    "audio",
    "video",
    "pdf",
    "math",
    "diagram",
    "callout",
    "footnote",
    "comment",
    "highlight",
    "task",
    "checkbox",
    "quote",
    "code",
    "fence",
    "rope",
    "cursor",
    "selection",
    "fold",
    "scroll",
    "pane",
    "tab",
    "split",
    "ribbon",
    "sidebar",
    "modal",
    "palette",
    "switcher",
    "hotkey",
    "command",
    "setting",
];

const AREAS: &[&str] = &[
    "Areas",
    "Projects",
    "Resources",
    "Archive",
    "People",
    "Meetings",
    "Reading",
    "Ideas",
];

const CALLOUTS: &[&str] = &[
    "note", "tip", "warning", "info", "quote", "example", "abstract", "question",
];

fn title_case(w: impl AsRef<str>) -> String {
    let mut c = w.as_ref().chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// A planned note: where it lives and what it is called, before content exists.
struct Plan {
    path: String,
    title: String,
    headings: Vec<String>,
}

fn stem(path: &str) -> &str {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.strip_suffix(".md").unwrap_or(name)
}

fn plan_notes(rng: &mut Rng, notes: usize) -> Vec<Plan> {
    let folder_count = (notes / 200).clamp(4, 400);
    let mut folders = Vec::with_capacity(folder_count);
    for _ in 0..folder_count {
        let area = rng.pick(AREAS);
        let depth = rng.range(1, 3);
        let mut f = area.to_string();
        for _ in 1..depth {
            let w = title_case(rng.pick(WORDS));
            let n = rng.below(40);
            let _ = write!(f, "/{w} {n}");
        }
        folders.push(f);
    }
    folders.sort();
    folders.dedup();

    let daily = notes / 7;
    let mut plans = Vec::with_capacity(notes);
    // * Each folder starts with an `Index.md` so basenames collide across folders,
    // * the case that exercises Obsidian's shortest-path tie-break.
    for f in &folders {
        if plans.len() >= notes {
            break;
        }
        plans.push(Plan {
            path: format!("{f}/Index.md"),
            title: "Index".to_string(),
            headings: vec!["Overview".to_string(), "Links".to_string()],
        });
    }
    let mut day = 0u32;
    while plans.len() < notes {
        let i = plans.len();
        if i % 7 == 0 && day < daily as u32 {
            let year = 2021 + day / 365;
            let doy = day % 365;
            let month = doy / 31 + 1;
            let dom = doy % 31 + 1;
            let name = format!("{year}-{month:02}-{dom:02}");
            plans.push(Plan {
                path: format!("Daily/{year}/{month:02}/{name}.md"),
                title: name,
                headings: vec!["Log".to_string(), "Tasks".to_string()],
            });
            day += 1;
            continue;
        }
        let folder = rng.pick(&folders);
        let a = title_case(rng.pick(WORDS));
        let b = title_case(rng.pick(WORDS));
        let title = format!("{a} {b} {i}");
        let hcount = rng.range(1, 4);
        let headings = (0..hcount)
            .map(|_| {
                let w = title_case(rng.pick(WORDS));
                format!("{w} {}", rng.below(100))
            })
            .collect();
        plans.push(Plan {
            path: format!("{folder}/{title}.md"),
            title,
            headings,
        });
    }
    plans
}

fn sentence(rng: &mut Rng, min_words: usize, max_words: usize) -> String {
    let words = rng.range(min_words, max_words);
    let mut s = String::new();
    for k in 0..words {
        let w = rng.pick(WORDS);
        if k == 0 {
            s.push_str(&title_case(w));
        } else {
            s.push(' ');
            s.push_str(w);
        }
    }
    s.push('.');
    s
}

fn wikilink(rng: &mut Rng, plans: &[Plan], target: usize) -> String {
    let t = &plans[target];
    let name = stem(&t.path);
    match rng.below(100) {
        0..=4 => format!("[[Missing Note {}]]", rng.below(1_000_000)),
        5..=9 => format!("[[{}]]", t.path.trim_end_matches(".md")),
        10..=19 => format!("[[{}|{}]]", name, rng.pick(WORDS)),
        20..=29 => format!("[[{}#{}]]", name, rng.pick(&t.headings)),
        30..=32 => format!("[[{}#^{}{}]]", name, rng.pick(WORDS), rng.below(1000)),
        _ => format!("[[{name}]]"),
    }
}

fn any_link(rng: &mut Rng, plans: &[Plan]) -> String {
    let target = rng.below(plans.len());
    wikilink(rng, plans, target)
}

fn note_body(rng: &mut Rng, plans: &[Plan], me: usize, attachments: usize) -> String {
    let plan = &plans[me];
    let mut s = String::with_capacity(2500);

    // * Frontmatter: tags as a list, sometimes aliases, a date, a link-valued property.
    s.push_str("---\n");
    let _ = writeln!(s, "title: {}", plan.title);
    s.push_str("tags:\n");
    for _ in 0..rng.range(1, 3) {
        let _ = writeln!(s, "  - {}/{}", rng.pick(WORDS), rng.pick(WORDS));
    }
    if rng.chance(40) {
        let _ = writeln!(
            s,
            "aliases:\n  - {} {}",
            title_case(rng.pick(WORDS)),
            title_case(rng.pick(WORDS))
        );
    }
    let _ = writeln!(
        s,
        "created: 20{:02}-{:02}-{:02}",
        rng.range(19, 25),
        rng.range(1, 12),
        rng.range(1, 28)
    );
    if rng.chance(30) {
        let _ = writeln!(
            s,
            "related: [[{}]]",
            stem(&plans[rng.below(plans.len())].path)
        );
    }
    s.push_str("---\n");

    let _ = writeln!(s, "# {}\n", plan.title);

    for (hi, heading) in plan.headings.iter().enumerate() {
        if hi > 0 {
            let _ = writeln!(s, "## {heading}\n");
        }
        for _ in 0..rng.range(1, 3) {
            let mut para = String::new();
            for _ in 0..rng.range(2, 5) {
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(&sentence(rng, 6, 16));
                if rng.chance(45) {
                    let _ = write!(para, " See {}.", any_link(rng, plans));
                }
                if rng.chance(15) {
                    let _ = write!(para, " #{}", rng.pick(WORDS));
                }
                if rng.chance(8) {
                    let _ = write!(para, " =={}==", rng.pick(WORDS));
                }
            }
            if rng.chance(10) {
                let _ = write!(para, " ^{}{}", rng.pick(WORDS), rng.below(1000));
            }
            s.push_str(&para);
            s.push_str("\n\n");
        }
        match rng.below(10) {
            0 | 1 => {
                for _ in 0..rng.range(2, 5) {
                    let done = if rng.chance(50) { "x" } else { " " };
                    let _ = writeln!(
                        s,
                        "- [{done}] {} {}",
                        sentence(rng, 3, 7),
                        any_link(rng, plans)
                    );
                }
                s.push('\n');
            }
            2 => {
                let fold = ["", "-", "+"][rng.below(3)];
                let _ = writeln!(
                    s,
                    "> [!{}]{fold} {}\n> {}\n",
                    rng.pick(CALLOUTS),
                    title_case(rng.pick(WORDS)),
                    sentence(rng, 9, 9)
                );
            }
            3 => {
                let _ = writeln!(
                    s,
                    "```rust\n// [[not a link]] #nottag\nfn {}() {{}}\n```\n",
                    rng.pick(WORDS)
                );
            }
            4 if attachments > 0 => {
                let _ = writeln!(s, "![[img-{}.png]]\n", rng.below(attachments));
            }
            5 => {
                let _ = writeln!(
                    s,
                    "| {} | {} |\n| --- | --- |\n| {} | {} |\n",
                    title_case(rng.pick(WORDS)),
                    title_case(rng.pick(WORDS)),
                    any_link(rng, plans),
                    rng.pick(WORDS)
                );
            }
            6 => {
                let _ = writeln!(s, "![[{}]]\n", stem(&plans[rng.below(plans.len())].path));
            }
            _ => {}
        }
    }
    s
}
