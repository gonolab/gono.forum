// The side-nav-toggle behavior module (docs/skins.md, "Behavior modules"): where the side navigation is a column
// beside the page (from 1100px up), a button at the start of the header hides and shows that column, and this browser
// remembers the choice (localStorage `gonof:side-nav`). While the column is hidden <html data-side-nav-hidden> is set
// and the page takes the whole width. From 1099px down the column folds into the header drawer and the button is
// hidden. It only starts beside side navigation without the header's boards, so the header has no board navigation
// whose widths router/nav_fit.rs fitted; without JavaScript the column simply stays.
(() => {
  const module = window.gonofModule?.('side-nav-toggle', { start: (scope, { reason }) => { if (reason === 'ready') start(); } });
  if (!module) return;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = module.enabled;
  const KEY = 'gonof:side-nav';
  let button = null;

  function stored() {
    try { return localStorage.getItem(KEY) === 'hidden'; } catch { return false; }
  }
  function store(hidden) {
    try {
      if (hidden) localStorage.setItem(KEY, 'hidden');
      else localStorage.removeItem(KEY);
    } catch { /* Without storage the choice lasts for this page. */ }
  }
  function apply(hidden) {
    if (hidden) root.setAttribute('data-side-nav-hidden', '');
    else root.removeAttribute('data-side-nav-hidden');
    if (!button) return;
    const label = t(hidden ? 'js-side-nav-show' : 'js-side-nav-hide');
    button.setAttribute('aria-expanded', String(!hidden));
    button.setAttribute('aria-label', label);
    button.title = label;
  }
  function start() {
    button?.remove();
    button = null;
    const inner = document.querySelector('.masthead__inner');
    if (!enabled() || root.dataset.nav !== 'side' || root.dataset.headerBoards !== 'false'
      || !document.querySelector('[data-side-nav]') || !inner) {
      root.removeAttribute('data-side-nav-hidden');
      return;
    }
    button = document.createElement('button');
    button.type = 'button';
    button.className = 'side-nav-toggle';
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.8');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('focusable', 'false');
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', 'M4 7h16M4 12h16M4 17h16');
    svg.append(path);
    button.append(svg);
    button.addEventListener('click', () => {
      const hidden = !root.hasAttribute('data-side-nav-hidden');
      store(hidden);
      apply(hidden);
    });
    inner.prepend(button);
    apply(stored());
  }

  // A boosted navigation puts the button in the new page's header, or shows the column again where the new page
  // does not load the module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  // Another tab of the site changed the choice.
  addEventListener('storage', event => { if (event.key === KEY && button) apply(stored()); });
})();
