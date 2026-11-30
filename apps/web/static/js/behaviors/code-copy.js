// The code-copy behavior module (docs/skins.md, "Behavior modules"): each code block of a post (pre > code in
// div.prose) gets a button that copies its code (button.code-copy, at the block's top end, the block marked
// data-enhanced="code-copy"), as Discourse's code blocks have. The button is named for screen readers, says what it
// did in a status line (p.code-copy__status, role="status", one per page) and is marked data-copied for two seconds;
// where copying is refused, the status line says so. Code blocks that arrive later get one too. Without JavaScript
// the blocks are as they were.
(() => {
  if (window.gonofBehaviorCodeCopy) return;
  window.gonofBehaviorCodeCopy = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('code-copy');
  const SVG = 'http://www.w3.org/2000/svg';

  function icon() {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [name, value] of [['viewBox', '0 0 24 24'], ['fill', 'none'], ['stroke', 'currentColor'], ['stroke-width', '1.8'], ['stroke-linecap', 'round'], ['stroke-linejoin', 'round'], ['aria-hidden', 'true'], ['focusable', 'false']]) svg.setAttribute(name, value);
    const rect = document.createElementNS(SVG, 'rect');
    for (const [name, value] of [['x', '8'], ['y', '8'], ['width', '12'], ['height', '12'], ['rx', '2']]) rect.setAttribute(name, value);
    const path = document.createElementNS(SVG, 'path');
    path.setAttribute('d', 'M16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2');
    svg.append(rect, path);
    return svg;
  }
  function status() {
    let line = document.querySelector('p.code-copy__status');
    if (!line) {
      line = document.createElement('p');
      line.className = 'code-copy__status sr-only';
      line.setAttribute('role', 'status');
      document.body.append(line);
    }
    return line;
  }
  async function copy(button, code) {
    const line = status();
    clearTimeout(Number(button.dataset.timer || 0));
    try {
      await navigator.clipboard.writeText(code.textContent);
      line.textContent = t('js-code-copied');
      button.setAttribute('data-copied', '');
    } catch {
      line.textContent = t('js-code-copy-failed');
    }
    button.dataset.timer = String(setTimeout(() => { button.removeAttribute('data-copied'); line.textContent = ''; }, 2000));
  }

  function enhance(scope) {
    if (!enabled()) return;
    const host = scope instanceof Element || scope instanceof Document ? scope : document;
    for (const pre of host.querySelectorAll('.prose pre:not([data-enhanced])')) {
      const code = pre.querySelector(':scope > code');
      if (!code) continue;
      pre.dataset.enhanced = 'code-copy';
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'code-copy';
      button.setAttribute('aria-label', t('js-code-copy'));
      button.title = t('js-code-copy');
      button.append(icon());
      button.addEventListener('click', () => copy(button, code));
      pre.append(button);
    }
  }

  document.addEventListener('gonof:ready', () => enhance(document));
  document.addEventListener('gonof:swap', () => enhance(document));
  if (document.readyState !== 'loading') enhance(document);
})();
