// The post-menu behavior module (docs/skins.md, "Behavior modules"): a post's actions as Discourse's post menu shows
// them, the like, a link, the "more" menu and Reply. Each floor's actions get a button that copies the floor's address
// (button.post-menu__link, before the post's tools; the address of the floor's time link, a.floor__time), which says
// so in a status line for screen readers (p.post-menu__status, one per page) and marks itself data-copied for two
// seconds; where copying is refused, the status line shows the address. Where the floor has its tools menu
// (div.mod-tools, folded by the post-tools-menu module), the bookmark, the downvote, the tip and Quote move into it,
// first among its items, each marked data-post-menu; a control that names itself only for screen readers gets its
// name in view too (span.post-menu__label, aria-hidden). Floors that arrive later (a posted reply, the next page,
// opened replies) and controls an answer replaces get the same treatment. Without JavaScript the actions stay a row.
(() => {
  if (window.gonofBehaviorPostMenu) return;
  window.gonofBehaviorPostMenu = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('post-menu');
  const SVG = 'http://www.w3.org/2000/svg';
  const MOVED = '.favorite-control, .downvote-control, .tip-picker, [id^="tip-"][data-tipped], .floor__action--quote';

  function icon() {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [name, value] of [['viewBox', '0 0 24 24'], ['fill', 'none'], ['stroke', 'currentColor'], ['stroke-width', '1.8'], ['stroke-linecap', 'round'], ['stroke-linejoin', 'round'], ['aria-hidden', 'true'], ['focusable', 'false']]) svg.setAttribute(name, value);
    for (const d of ['M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1', 'M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1']) {
      const path = document.createElementNS(SVG, 'path');
      path.setAttribute('d', d);
      svg.append(path);
    }
    return svg;
  }
  function status() {
    let line = document.querySelector('p.post-menu__status');
    if (!line) {
      line = document.createElement('p');
      line.className = 'post-menu__status sr-only';
      line.setAttribute('role', 'status');
      document.body.append(line);
    }
    return line;
  }
  async function copy(button, url) {
    const line = status();
    clearTimeout(Number(button.dataset.timer || 0));
    try {
      await navigator.clipboard.writeText(url);
      line.textContent = t('js-post-link-copied');
      button.setAttribute('data-copied', '');
    } catch {
      line.textContent = t('js-share-copy-by-hand', { url });
    }
    button.dataset.timer = String(setTimeout(() => { button.removeAttribute('data-copied'); line.textContent = ''; }, 2000));
  }
  // A control in the menu whose name is only for screen readers shows it.
  function label(control) {
    const target = control.matches('form') ? control.querySelector('button') : control.matches('details') ? control.querySelector(':scope > summary') : control;
    if (!target || target.querySelector('.post-menu__label, .actions-bar__label, .floor__action-label')) return;
    const name = target.getAttribute('aria-label');
    if (!name) return;
    const span = document.createElement('span');
    span.className = 'post-menu__label';
    span.setAttribute('aria-hidden', 'true');
    span.textContent = name;
    target.append(span);
  }

  function process(scope) {
    if (!enabled()) return;
    for (const bar of scope.querySelectorAll('.floor .actions-bar')) {
      const floor = bar.closest('.floor');
      const time = floor.querySelector(':scope > .row-body > .floor__head a.floor__time');
      if (time && !bar.querySelector(':scope > .post-menu__link')) {
        const button = document.createElement('button');
        button.type = 'button';
        button.className = 'icon-button post-menu__link';
        button.setAttribute('aria-label', t('js-post-link'));
        button.title = t('js-post-link');
        button.append(icon());
        button.addEventListener('click', () => copy(button, new URL(time.getAttribute('href'), location.href).href));
        const tools = bar.querySelector(':scope > .mod-tools');
        bar.insertBefore(button, tools);
      }
      const items = bar.querySelector(':scope > .mod-tools .mod-tools__items');
      if (!items) continue;
      const moved = [...bar.querySelectorAll(`:scope > :is(${MOVED})`)];
      for (const control of moved.reverse()) {
        control.setAttribute('data-post-menu', '');
        items.prepend(control);
      }
      for (const control of items.querySelectorAll(`:scope > :is(${MOVED})`)) {
        control.setAttribute('data-post-menu', '');
        label(control);
      }
    }
  }

  document.addEventListener('gonof:ready', () => process(document));
  // An answer may replace a control in a menu (the bookmark, the downvote) or bring floors: the whole page again.
  document.addEventListener('gonof:swap', () => process(document));
  if (document.readyState !== 'loading') process(document);
})();
