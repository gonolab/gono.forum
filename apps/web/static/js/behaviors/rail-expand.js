// The rail-expand behavior module (docs/skins.md, "Behavior modules"): under the rail header, a button at the foot of
// the start rail widens the rail to show each destination's name beside its icon. The choice is kept in a cookie this
// browser sends (its name in <meta name="gonof-rail-cookie">), so the server writes <html data-rail-expanded> on every
// page itself: pages open at the width the reader chose, also those that load no modules (sign-in, sign-up).
// behaviors.css gives the rail its width (--rail-start-w) and the page moves over. The site's other tabs follow the
// change through localStorage (`gonof:rail`). From 1099px down the side navigation folds into the drawer and the
// button goes with it. Without JavaScript the rail stays as the server wrote it.
(() => {
  const module = window.gonofModule?.('rail-expand', { start: (scope, { reason }) => { if (reason === 'ready') start(); } });
  if (!module) return;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = module.enabled;
  const KEY = 'gonof:rail';
  const YEAR = 365 * 24 * 60 * 60;
  let button = null;

  function store(expanded) {
    const name = document.querySelector('meta[name="gonof-rail-cookie"]')?.content;
    if (name && /^[A-Za-z0-9_-]+$/.test(name)) {
      const secure = location.protocol === 'https:' ? '; Secure' : '';
      document.cookie = `${name}=${expanded ? 'wide' : ''}; Path=/; Max-Age=${expanded ? YEAR : 0}; SameSite=Lax${secure}`;
    }
    // Tells the site's other tabs.
    try { localStorage.setItem(KEY, expanded ? 'expanded' : 'narrow'); } catch { /* They follow on their next page. */ }
  }
  function apply(expanded) {
    if (expanded) root.setAttribute('data-rail-expanded', '');
    else root.removeAttribute('data-rail-expanded');
    if (!button) return;
    const label = t(expanded ? 'js-rail-collapse' : 'js-rail-expand');
    button.setAttribute('aria-expanded', String(expanded));
    button.setAttribute('aria-label', label);
    button.title = label;
  }
  function start() {
    button?.remove();
    button = null;
    const rail = document.querySelector('[data-side-nav]');
    if (!enabled() || root.dataset.header !== 'rail' || !rail) return;
    button = document.createElement('button');
    button.type = 'button';
    button.className = 'rail-expand';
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
    path.setAttribute('d', 'm6 7 5 5-5 5M13 7l5 5-5 5');
    svg.append(path);
    button.append(svg);
    button.addEventListener('click', () => {
      const expanded = !root.hasAttribute('data-rail-expanded');
      store(expanded);
      apply(expanded);
    });
    rail.append(button);
    // The server wrote the reader's choice on <html>.
    apply(root.hasAttribute('data-rail-expanded'));
  }

  // A boosted navigation puts the button in the new page's rail, or forgets it where the new page does not load the
  // module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  // Another tab of the site changed the choice.
  addEventListener('storage', event => {
    if (event.key === KEY && button && event.newValue) apply(event.newValue === 'expanded');
  });
})();
