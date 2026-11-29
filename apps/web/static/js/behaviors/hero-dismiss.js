// The hero-dismiss behavior module (docs/skins.md, "Behavior modules"): a close button on the welcome, the site-intro
// block of a page head. Closing it keeps the welcome's key (data-hero-key, from its words) in a cookie this browser
// sends (its name in <meta name="gonof-hero-cookie">), so the server leaves that welcome out of later pages; a welcome
// with other words has another key and shows again. The band goes with the welcome when nothing else is in it, and
// the focus moves to the main region. Without JavaScript the welcome stays.
(() => {
  if (window.gonofBehaviorHeroDismiss) return;
  window.gonofBehaviorHeroDismiss = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('hero-dismiss');
  const YEAR = 365 * 24 * 60 * 60;

  function keep(key) {
    const name = document.querySelector('meta[name="gonof-hero-cookie"]')?.content;
    if (!name || !/^[A-Za-z0-9_-]+$/.test(name) || !/^[0-9a-f]{12}$/.test(key)) return;
    const secure = location.protocol === 'https:' ? '; Secure' : '';
    document.cookie = `${name}=${key}; Path=/; Max-Age=${YEAR}; SameSite=Lax${secure}`;
  }
  function close(intro) {
    keep(intro.dataset.heroKey || '');
    const head = intro.parentElement;
    intro.remove();
    // The band holds nothing else: it goes too.
    const band = head?.closest('.page-hero');
    if (band && head && !head.children.length) band.remove();
    document.getElementById('main')?.focus();
  }
  function start() {
    if (!enabled()) return;
    for (const intro of document.querySelectorAll('.site-intro[data-hero-key]:not([data-enhanced])')) {
      intro.dataset.enhanced = 'hero-dismiss';
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'hero-dismiss';
      const label = t('js-hero-dismiss');
      button.setAttribute('aria-label', label);
      button.title = label;
      const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
      svg.setAttribute('viewBox', '0 0 24 24');
      svg.setAttribute('fill', 'none');
      svg.setAttribute('stroke', 'currentColor');
      svg.setAttribute('stroke-width', '1.8');
      svg.setAttribute('stroke-linecap', 'round');
      svg.setAttribute('aria-hidden', 'true');
      svg.setAttribute('focusable', 'false');
      const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
      path.setAttribute('d', 'M6 6l12 12M18 6 6 18');
      svg.append(path);
      button.append(svg);
      button.addEventListener('click', () => close(intro));
      intro.append(button);
    }
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', start);
  if (document.readyState !== 'loading') start();
})();
