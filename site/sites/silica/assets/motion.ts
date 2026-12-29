// Copy buttons on the manual's code blocks.
//
// The button is created here rather than in the vendored builder's markup, so
// shared/ stays byte-identical and a code block without JavaScript still reads
// as plain code.
(function () {
  'use strict';

  for (const fig of document.querySelectorAll<HTMLElement>('.prose figure.code')) {
    const code = fig.querySelector('code');
    if (!code) continue;
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'copy-code';
    btn.textContent = 'Copy';
    btn.setAttribute('aria-label', 'Copy code');
    let timer: number | undefined;
    const mark = (ok: boolean): void => {
      btn.textContent = ok ? 'Copied' : 'Copy failed';
      btn.classList.toggle('done', ok);
      clearTimeout(timer);
      timer = window.setTimeout(() => {
        btn.textContent = 'Copy';
        btn.classList.remove('done');
      }, 1400);
    };
    btn.addEventListener('click', () => {
      const text = code.textContent || '';
      if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(text).then(() => mark(true), () => mark(false));
        return;
      }
      const ta = document.createElement('textarea');
      ta.value = text;
      document.body.appendChild(ta);
      ta.select();
      const ok = document.execCommand('copy');
      ta.remove();
      mark(ok);
    });
    fig.appendChild(btn);
  }
})();
