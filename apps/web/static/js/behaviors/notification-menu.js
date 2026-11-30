// The notification-menu behavior module (docs/skins.md, "Behavior modules"): for signed-in members, a bell button in
// the header's tools (button.notification-menu__toggle, aria-expanded, named by the notifications link it stands
// beside, with the unread count as a badge) that opens the latest notifications in a panel under it
// (div.notification-menu) instead of leaving the page. The panel holds the notification list of `/my/notifications`,
// fetched as an HTMX request and added with htmx.swap, so its buttons (open, mark read, mark all read) work as on that
// page and update the header's link and dot; a link at its foot leads to the page. The header's link, which the bell
// stands in for, is hidden while the bell is there. Escape or a click outside closes
// the panel and Escape returns the focus to the bell. On the notifications page itself the bell is a plain link
// there. Without JavaScript the header keeps its notifications link.
(() => {
  const module = window.gonofModule?.('notification-menu', {
    start: (scope, { reason }) => {
      if (reason === 'ready') { start(); return; }
      // A notification read in the panel updated the header's link out of band.
      const button = document.querySelector('.notification-menu__toggle');
      if (button) sync(button);
    },
  });
  if (!module) return;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = module.enabled;
  const base = () => root.dataset.base || '';
  const page = () => `${base()}/my/notifications`;

  function count() {
    const value = document.getElementById('notification-link')?.dataset.unreadCount || '0';
    return /^\d+$/.test(value) ? Number(value) : 0;
  }
  function sync(button) {
    const unread = count();
    const link = document.getElementById('notification-link');
    // The bell stands in for the header's link, which stays for the unread dot it carries (out-of-band updates bring
    // it back, so this runs again after them).
    if (link) link.hidden = true;
    button.setAttribute('aria-label', link?.getAttribute('aria-label') || t('js-notifications'));
    button.title = button.getAttribute('aria-label');
    let badge = button.querySelector('.notification-menu__count');
    if (!unread) { badge?.remove(); return; }
    if (!badge) {
      badge = document.createElement('span');
      badge.className = 'notification-menu__count';
      badge.setAttribute('aria-hidden', 'true');
      button.append(badge);
    }
    badge.textContent = unread > 99 ? '99+' : String(unread);
  }
  function close(button, focus) {
    const panel = document.getElementById(button.getAttribute('aria-controls'));
    if (!panel || panel.hidden) return;
    panel.hidden = true;
    button.setAttribute('aria-expanded', 'false');
    if (focus) button.focus();
  }
  async function open(button) {
    const panel = document.getElementById(button.getAttribute('aria-controls'));
    panel.hidden = false;
    button.setAttribute('aria-expanded', 'true');
    const body = panel.querySelector('.notification-menu__body');
    body.replaceChildren();
    body.setAttribute('aria-busy', 'true');
    try {
      const response = await fetch(page(), { credentials: 'same-origin', headers: { 'HX-Request': 'true' } });
      if (!response.ok || !(response.headers.get('content-type') || '').includes('text/html')) throw new Error('not a page');
      const html = await response.text();
      if (!new DOMParser().parseFromString(html, 'text/html').getElementById('notification-list')) throw new Error('no list');
      htmx.swap(body, html, { swapStyle: 'innerHTML', swapDelay: 0, settleDelay: 0, ignoreTitle: true }, { select: '#notification-list' });
    } catch {
      window.location.href = page();
    } finally {
      body.removeAttribute('aria-busy');
    }
  }
  function start() {
    document.querySelector('.notification-menu__toggle')?.remove();
    document.querySelector('.notification-menu')?.remove();
    const link = document.getElementById('notification-link');
    const tools = link?.closest('.masthead__tools');
    if (!enabled() || !link || !tools || window.location.pathname.startsWith(page())) return;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'notification-menu__toggle';
    button.dataset.enhanced = 'notification-menu';
    button.setAttribute('aria-expanded', 'false');
    button.setAttribute('aria-controls', 'notification-menu');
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
    path.setAttribute('d', 'M6 9a6 6 0 0 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9ZM10 20a2 2 0 0 0 4 0');
    svg.append(path);
    button.append(svg);
    const panel = document.createElement('div');
    panel.className = 'notification-menu';
    panel.id = 'notification-menu';
    panel.hidden = true;
    const body = document.createElement('div');
    body.className = 'notification-menu__body';
    const foot = document.createElement('a');
    foot.className = 'notification-menu__all';
    foot.href = page();
    foot.textContent = t('js-notifications-all');
    panel.append(body, foot);
    link.after(button, panel);
    sync(button);
    button.addEventListener('click', () => {
      if (panel.hidden) open(button);
      else close(button, false);
    });
  }

  // A boosted navigation puts the bell in the new page's header, or leaves it out where the new page does not load
  // the module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  document.addEventListener('click', event => {
    const button = document.querySelector('.notification-menu__toggle');
    if (!button || button.contains(event.target)) return;
    const panel = document.getElementById('notification-menu');
    if (panel && !panel.contains(event.target)) close(button, false);
  });
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape') return;
    const button = document.querySelector('.notification-menu__toggle');
    const panel = document.getElementById('notification-menu');
    if (button && panel && !panel.hidden) close(button, true);
  });
})();
