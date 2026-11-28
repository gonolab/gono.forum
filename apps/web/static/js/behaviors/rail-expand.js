// The rail-expand behavior module (docs/skins.md, "Behavior modules"): under the rail header, a button at the foot of
// the start rail widens the rail to show each destination's name beside its icon, and this browser remembers the
// choice (localStorage `gonof:rail`). While the rail is wide <html data-rail-expanded> is set; behaviors.css gives the
// rail its width (--rail-start-w) and the page moves over. From 1099px down the side navigation folds into the drawer
// and the button goes with it. Without JavaScript the rail stays narrow, its names a tooltip and for screen readers.
(() => {
  if (window.gonofBehaviorRailExpand) return;
  window.gonofBehaviorRailExpand = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('rail-expand');
  const KEY = 'gonof:rail';
  let button = null;

  function stored() {
    try { return localStorage.getItem(KEY) === 'expanded'; } catch { return false; }
  }
  function store(expanded) {
    try {
      if (expanded) localStorage.setItem(KEY, 'expanded');
      else localStorage.removeItem(KEY);
    } catch { /* Without storage the choice lasts for this page. */ }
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
    if (!enabled() || root.dataset.header !== 'rail' || !rail) {
      root.removeAttribute('data-rail-expanded');
      return;
    }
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
    apply(stored());
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  // Another tab of the site changed the choice.
  addEventListener('storage', event => { if (event.key === KEY && button) apply(stored()); });
})();
