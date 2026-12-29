### feat(site): motion pass — copy buttons on code blocks, page entry and scroll rise

- Manual code blocks get a copy button with a confirmation state; it is injected
  by a site-local `motion.ts` so the vendored builder stays byte-identical.
- Marketing pages get a staggered hero entrance and scroll-linked rise for band
  content, both disabled under `prefers-reduced-motion`; manual pages stay still.
