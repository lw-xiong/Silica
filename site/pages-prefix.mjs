#!/usr/bin/env node
// Rewrites a built site for a GitHub Pages project deployment under /<repo>/.
//
// The builder emits a site rooted at the host's own domain (that is what the
// informational site serves), and three groups of URLs are written against
// that root: absolute hrefs and srcs inside the pass-through .html pages, the
// canonical/og:url the template emits, and the sitemap, robots and search-index
// entries. A project page is served at https://<user>.github.io/<repo>/, so
// every one of them has to carry the prefix or the deploy resolves only at the
// root. Run it after `node build.mjs <site>` with site.json already patched to
// the deployment's baseUrl and host.

import { readdirSync, readFileSync, writeFileSync, existsSync } from 'node:fs';
import path from 'node:path';

const ROOT = process.argv[2] || 'dist/silica';
const BASE = (process.argv[3] || '/Silica/').replace(/\/?$/, '/');
const HOST = 'lw-xiong.github.io';

const walk = (dir) => readdirSync(dir, { withFileTypes: true })
  .flatMap((e) => (e.isDirectory() ? walk(path.join(dir, e.name)) : [path.join(dir, e.name)]));

const rewrite = (s) => s
  // A pass-through page (content/*.html) and the 404 are served verbatim, so
  // their root-absolute links never saw the builder's baseUrl.
  .replace(/(href|src)="\/(?!Silica\/)/g, '$1="/Silica/')
  // Canonical and og:url are emitted against the site's own host at the root.
  .replace(new RegExp(`https://${HOST}/`, 'g'), `https://${HOST}${BASE}`)
  // Search results navigate to the indexed URL; without the prefix a click
  // leaves the project page for a path the host serves from nothing.
  .replace(/"u":"\/(?!Silica\/)/g, `"u":"${BASE}`)
  // Browsers cache the tab icon by URL, so a favicon rewritten at the same
  // address keeps showing the old mark until the cache is cleared by hand.
  // Versioning the URL forces the fetch; bump the query on every mark change.
  .replace(/(href=")\/Silica\/assets\/favicon\.svg(")/g, '$1/Silica/assets/favicon.svg?v=crystal$2');

let files = 0;
const missing = [];
for (const f of walk(ROOT)) {
  const isPage = f.endsWith('.html');
  const isIndex = ['sitemap.xml', 'robots.txt', 'search-index.json', 'llms.txt'].includes(path.basename(f));
  if (!isPage && !isIndex) continue;
  const before = readFileSync(f, 'utf8');
  const after = rewrite(before);
  // The builder's own link check walks hrefs; a deleted asset only shows up as
  // a broken img at runtime, so verify every asset reference resolves on disk.
  if (isPage) {
    for (const m of after.matchAll(/(?:href|src)="\/Silica\/assets\/[^"]*"/g)) {
      const ref = m[0].slice(m[0].indexOf('"') + 1, -1).slice(BASE.length).replace(/\?.*$/, '');
      if (!existsSync(path.join(ROOT, ref))) missing.push(`${f} -> ${ref}`);
    }
  }
  if (after !== before) {
    writeFileSync(f, after);
    files += 1;
  }
}
if (missing.length) {
  console.error(`pages-prefix: ${missing.length} missing asset(s):`);
  for (const m of missing) console.error(`  ${m}`);
  process.exitCode = 1;
}
console.log(`pages-prefix: rewrote ${files} file(s) under ${BASE}`);