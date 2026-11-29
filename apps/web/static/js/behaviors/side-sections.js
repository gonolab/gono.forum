// The side-sections behavior module (docs/skins.md, "Behavior modules"): in the side navigation, the heading of the
// board tree (h2.block-nav__title, where the skin shows it) holds a button (button.side-section__toggle,
// aria-expanded, aria-controls the tree) that folds the tree and the link to the forum directory away and brings them
// back, as Discourse folds the sections of its sidebar. A folded block carries data-folded, which turns the chevron,
// and its tree and directory link are hidden (the hidden attribute, which no skin can show). The folded blocks' ids
// are kept in a cookie this browser sends (its name in <meta name="gonof-side-cookie">), so the server writes them
// folded itself: every page opens with the sections as the reader left them, and nothing moves once it has loaded.
// Without JavaScript the sections stay open.
(() => {
  if (window.gonofBehaviorSideSections) return;
  window.gonofBehaviorSideSections = true;
  const root = document.documentElement;
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('side-sections');
  const KEY = 'gonof:side';
  const YEAR = 365 * 24 * 60 * 60;
  const ID = /^[a-z][a-z0-9-]{0,31}$/;

  const sections = () => [...document.querySelectorAll('.side-nav .block-nav[data-block]')]
    .filter(block => block.querySelector(':scope > .block-nav__title') && ID.test(block.dataset.block));

  function store() {
    const ids = sections().filter(block => block.hasAttribute('data-folded')).map(block => block.dataset.block);
    const name = document.querySelector('meta[name="gonof-side-cookie"]')?.content;
    if (name && /^[A-Za-z0-9_-]+$/.test(name)) {
      const secure = location.protocol === 'https:' ? '; Secure' : '';
      document.cookie = `${name}=${ids.join('.')}; Path=/; Max-Age=${ids.length ? YEAR : 0}; SameSite=Lax${secure}`;
    }
    // Tells the site's other tabs.
    try { localStorage.setItem(KEY, ids.join('.')); } catch { /* They follow on their next page. */ }
  }
  function apply(block, folded) {
    block.toggleAttribute('data-folded', folded);
    for (const part of block.querySelectorAll(':scope > :is(.block-boards__tree, .block-nav__all)')) part.hidden = folded;
    block.querySelector('.side-section__toggle')?.setAttribute('aria-expanded', String(!folded));
  }
  function start() {
    if (!enabled()) return;
    for (const block of sections()) {
      const heading = block.querySelector(':scope > .block-nav__title');
      // Hidden by the skin: nothing to hold the button.
      if (heading.querySelector('.side-section__toggle') || getComputedStyle(heading).display === 'none') continue;
      const tree = block.querySelector(':scope > .block-boards__tree');
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'side-section__toggle';
      button.dataset.enhanced = 'side-sections';
      if (tree?.id) button.setAttribute('aria-controls', tree.id);
      const label = document.createElement('span');
      label.className = 'side-section__label';
      label.append(...heading.childNodes);
      const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
      svg.setAttribute('class', 'side-section__chevron');
      svg.setAttribute('viewBox', '0 0 24 24');
      svg.setAttribute('fill', 'none');
      svg.setAttribute('stroke', 'currentColor');
      svg.setAttribute('stroke-width', '2');
      svg.setAttribute('stroke-linecap', 'round');
      svg.setAttribute('stroke-linejoin', 'round');
      svg.setAttribute('aria-hidden', 'true');
      svg.setAttribute('focusable', 'false');
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      path.setAttribute('d', 'm6 9 6 6 6-6');
      svg.append(path);
      button.append(svg, label);
      heading.append(button);
      button.addEventListener('click', () => {
        apply(block, !block.hasAttribute('data-folded'));
        store();
      });
      // The server wrote the reader's choice on the block.
      apply(block, block.hasAttribute('data-folded'));
    }
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  // Another tab of the site changed the choice.
  addEventListener('storage', event => {
    if (event.key !== KEY || event.newValue === null) return;
    const folded = event.newValue.split('.');
    for (const block of sections()) apply(block, folded.includes(block.dataset.block));
  });
  if (document.readyState !== 'loading') start();
})();
