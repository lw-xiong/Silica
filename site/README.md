# silica.cc

The informational site and the manual, built to static files. It moved here
from `/sites/silica` on 2026-10-20, when silica.cc replaced
`silica.`. Nothing redirects from the old name: it was never
announced anywhere, and its DNS record is already gone.

```
npm install     # two dependencies: marked, typescript
npm run build   # tsc, then -> dist/silica
npm run serve   # build, then serve it on http://localhost:4321/
npm run watch   # the same, rebuilding on every change
npm run typecheck   # tsc alone, no build
```

The build exits 1 if any internal link or in-page anchor does not resolve, so
a cross-reference into the manual cannot rot unnoticed.

## Why the builder is vendored

`build.mjs`, `lib/` and `shared/` are a copy of the builder in the
`` repository, which also builds `` and
`lapstack.`. They are kept **byte-identical on purpose**, so a fix
made on either side can be copied across whole rather than merged, with two
deliberate exceptions:

- `package.json` names this copy and defaults its scripts to the one site.
- `lib/highlight.mjs` highlights `silica` as a shell command, where the other
  copy knows `lapstack`.

and one structural one:

- the two client scripts are TypeScript sources. `shared/site.js` is
  `shared/site.ts` and `sites/silica/assets/platform.js` is
  `sites/silica/assets/platform.ts`; `tsc -p .` runs first in every script
  and emits the `.js` beside the source, which the asset copy already picks
  up. The emitted files are gitignored and regenerated on every build, so
  the builder's copy step is unchanged and the upstream diff stays a
  rename plus the types. `tsconfig.json` includes only `shared/**/*.ts` and
  `sites/**/*.ts`, so the vendored `.mjs` builder itself is not compiled.

The alternative, flattening `sites/silica/` to the repository root and
editing `build.mjs` to match, would have bought a shorter path at the cost of
a permanent diff against the upstream builder. Hence the slightly redundant
`site/sites/silica/`.

## Layout

```
build.mjs              routes, assets, search index, sitemap, link check
lib/markdown.mjs       front matter, marked renderer (anchors, callouts, TOC)
lib/highlight.mjs      dependency-free highlighter (shell, rust, json, lua, toml)
lib/template.mjs       the page shell: top bar, sidebar, on-this-page, pager, footer
shared/                copied into /assets, site.css, site.ts, Fira fonts
sites/silica/site.json host, nav, sidebar order, footer, the CTA button
sites/silica/content/  the pages; .md is rendered, .html is passed through
sites/silica/assets/   logo.svg, favicon.svg, silica.css, platform.ts and Inter, over shared/
sites/silica/assets/img/app/  the README's recordings, copied by `just site-media`
dist/silica/           the output to deploy (gitignored)
tsconfig.json          compiles shared/ and sites/ .ts sources; the .mjs builder stays out
pages-prefix.mjs       rewrites a built site onto a deployment base (GitHub Pages)
```

A page at `content/docs/app/files.md` is served at `/docs/app/files/`. Front
matter takes `title`, `description`, `layout` (`doc` or `page`) and `noindex`;
pages under `/docs` default to the `doc` layout. The sidebar order lives in
`site.json`, and the prev/next pager follows it, so a new page has to be added
there to be reachable.

## The look

`shared/site.css` is the vendored builder's stylesheet and is not edited here.
Everything that makes silica.cc look like Silica rather than like  is
in `sites/silica/assets/silica.css`, which the page loads after it: the type,
the neutral ramp, and the geometry.

The short version of what it does, the long version is the comment at the top
of the file:

- **Inter**, the same faces the application bundles, so the manual and the app
  read as one product. Fira Mono stays, and carries every micro-label: card
  kickers, rail headings, badges, table headers, the code-block language.
- **A warm neutral ramp**, near-black rather than blue-grey in the dark theme,
  paper rather than white in the light one. The accent hues are untouched; they
  are the ones fixed in `docs/silica/Silica.md`.
- **Chrome removed.** Cards drop their fill and their box for a single hairline
  above them, which is also what makes the grid safe to wrap: a row of four
  cards in three columns leaves no half-empty panel behind. Section rules run
  the full width of the window, radii drop to 3 px, and the structure is the
  lines and the whitespace.
- **One loud thing per page.** The primary action is ink on paper, inverted,
  rather than an orange button, so the orange left on the page is the links and
  the kickers.

## The type

`assets/fonts/inter-{400,500,600}.woff2` and `inter-400-italic.woff2` are
subset from the TTFs the app bundles, `crates/silica/assets/fonts` in this
repository, to Latin plus the punctuation, arrows and marks the content uses, about 26 KB a face. 700 maps to 600 on purpose: Inter's SemiBold is already the
weight the headings want. Inter is under the SIL Open Font License, and
`assets/fonts/LICENSE-Inter.txt` ships beside the faces, as Fira's does in
`shared/fonts/`.

To cut them again after changing the subset:

```
nix-shell -p 'python3.withPackages (ps: [ ps.fonttools ps.brotli ps.zopfli ])'
U="U+0000-00FF,U+0131,U+0152-0153,U+02BB-02BC,U+02C6,U+02DA,U+02DC,U+2000-206F,\
U+2074,U+20AC,U+2122,U+2190-2199,U+21B5,U+2212,U+2215,U+2248,U+2260,U+2264-2265,\
U+2502,U+2505,U+25A0-25A1,U+25B6,U+25CF,U+2605,U+2610-2611,U+2630,U+2713-2714,\
U+2717,U+2726,U+FEFF,U+FFFD"
pyftsubset ../crates/silica/assets/fonts/Inter-Regular.ttf --unicodes="$U" \
  --layout-features=kern,liga,calt,tnum,ccmp,mark,mkmk \
  --flavor=woff2 --output-file=sites/silica/assets/fonts/inter-400.woff2
```

## The recordings

`assets/img/app/` is a copy of `docs/img/app/` in this repository, the GIFs and screenshots
the README is illustrated with, made by `tools/readme-recording` over the control socket. The
builder publishes what is under `assets/`, so they have to live here too; `just site-media`
from the repository root re-cuts the copy, the way the logo's copies are re-cut from the
master. Change a recording at the source, not here.

They are 3.5 MB together and every one is `loading="lazy"` with its intrinsic `width` and
`height` in the markup, so a page costs its text until the reader scrolls to the figure, and
nothing reflows when the bytes land. `figure.shot` in `silica.css` is what styles them.

## The one script

`assets/platform.ts` (emitted as `platform.js`, which `site.json`'s `scripts` lists) points the download buttons at the
visitor's platform: it rewrites the `[data-dl-main]` button's href and label, and marks the
matching `.dl-grid` card `[data-you]`. Every address in the markup is already a working direct
download and Linux is what ships in the HTML, so with JavaScript off the pages stand as
written. Android and iOS deliberately match nothing, there is no build for either.

## The marks

`assets/logo.png` is the master itself — `crates/silica/assets/logo.png`,
the crystal-in-ore mark the application is installed with, transparent
background. The site ships that file rather than a redrawn copy, so the
top-bar mark and the desktop icon are the same art. `assets/favicon.svg` is
that raster wrapped in an SVG shell at 96 px, the way `tools/app-icons/cut.py`
builds the hicolor scalable icon. Change the mark at its master and re-cut the
app icons and this copy; never redraw it for one surface.

## Deploying

`dist/silica` is plain static files. `404.html`, `robots.txt`, `sitemap.xml`
and `search-index.json` are generated; search is client-side against that
index, and there is no server. silica.cc is served by the Hostinger VPS
(NixOS, `hosts/vps` in `~/bstore2/raga/nix`): nginx from `/var/www/silica.cc`,
a certificate from Let's Encrypt, DNS-only, no proxy in front, as the privacy
page says. From the nix repository, `just deploy-silica` builds and rsyncs
this site, and `just rebuild-vps` applies the server configuration.

### Cutting a release

The content carries the version, and the download addresses carry the tag, so a release
touches the site in six places. Grep the current version first — `grep -rn '0.9.64'
sites/silica/content` finds them all:

1. `content/index.html` — the badge, the footer's version line, the "built from the
   `v…` tag" line, and the "What is in …" link.
2. `content/download.html` — the front-matter description, the badge, the three download
   buttons' hrefs and labels, the three `about … MB` sizes (the release's asset sizes),
   and the `sha256sum -c …` example.
3. `content/releases.html` — the description, the "Current:" badge, the current-release
   section, and a row per release; the three published releases and the source tags are
   different things and the page says so.
4. `content/docs/index.md`, `docs/what-silica-is.md`, `docs/reference/differences.md` and
   `legal.md` — the version in the warning and readiness wording.
5. Any count or measurement that moved: `docs/reference/commands.md` ids and names,
   `docs/reference/performance.md` and the README's benchmark table (re-run
   `silica-bench`), the corpus count (the corpus test prints it).
6. Push, then check the deploy run — the assertions fail the build on a dead asset, which
   is what a wrong download href is.

The app's own release procedure is unchanged: bump `Cargo.toml` and the README's badge
together, tag `v*`, and let the release workflow publish.

### The GitHub Pages project page

`.github/workflows/pages.yml` publishes the same build at
`https://lw-xiong.github.io/Silica/`. A project page is served under
`/<repo>/`, which the build does not know about, so the workflow patches
`site.json` onto that base (`baseUrl`, `host`) before building and then runs
`node pages-prefix.mjs dist/silica /Silica/`, which brings the URLs the
builder writes against its own root onto the same base: the verbatim
`content/*.html` pages and the 404, the canonical and og:url, the sitemap and
robots, and the search index. It also versions the favicon URL
(`?v=crystal`), because a browser caches the tab icon by URL and would keep
the previous mark at the old address until its cache was cleared by hand;
bump the query on every mark change. The workflow asserts the result — every
internal link, canonical, sitemap and index entry carries the base, and the
artifacts a reader can land on are all present — before the upload. The VPS
deploy is untouched: it builds from the same source with the root base in
`site.json`.
