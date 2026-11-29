// The account-notifications behavior module (docs/skins.md, "Behavior modules"): for signed-in members, the
// notifications join the account menu, as Discourse's user menu holds them, instead of a bell of their own. The
// avatar carries the unread count as a badge (span.account-notifications__count, in place of the core's dot), and the
// menu (div.account-menu, data-enhanced="account-notifications") gets two tabs along its end side (role="tablist"):
// the notifications, which it opens on, and the member's own links and log-out, as before. The notifications tab
// holds the list of `/my/notifications`, fetched as an HTMX request each time the menu opens and added with
// htmx.swap, so its buttons (open, mark read, mark all read) work as on that page and update the badge; a link at its
// foot leads to the page. The arrow keys move between the tabs. On the notifications page itself the menu stays as it
// is. Without JavaScript the menu keeps its links, the notifications page among them.
(() => {
  if (window.gonofBehaviorAccountNotifications) return;
  window.gonofBehaviorAccountNotifications = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('account-notifications');
  const base = () => root.dataset.base || '';
  const page = () => `${base()}/my/notifications`;
  const SVG = 'http://www.w3.org/2000/svg';

  function count() {
    const value = document.getElementById('notification-link')?.dataset.unreadCount || '0';
    return /^\d+$/.test(value) ? Number(value) : 0;
  }
  function icon(d) {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [name, value] of [['viewBox', '0 0 24 24'], ['fill', 'none'], ['stroke', 'currentColor'], ['stroke-width', '1.8'], ['stroke-linecap', 'round'], ['stroke-linejoin', 'round'], ['aria-hidden', 'true'], ['focusable', 'false']]) svg.setAttribute(name, value);
    const path = document.createElementNS(SVG, 'path');
    path.setAttribute('d', d);
    svg.append(path);
    return svg;
  }
  // The badge on the avatar and on the notifications tab.
  function sync() {
    const unread = count();
    const text = unread > 99 ? '99+' : String(unread);
    for (const host of document.querySelectorAll('.account-nav__avatar[data-enhanced="account-notifications"], .account-tabs__tab--notifications')) {
      let badge = host.querySelector(':scope > .account-notifications__count');
      if (!unread) { badge?.remove(); continue; }
      if (!badge) {
        badge = document.createElement('span');
        badge.className = 'account-notifications__count';
        badge.setAttribute('aria-hidden', 'true');
        host.append(badge);
      }
      badge.textContent = text;
    }
  }
  function select(menu, which, focus, fetch = true) {
    for (const tab of menu.querySelectorAll('.account-tabs__tab')) {
      const on = tab.dataset.tab === which;
      tab.setAttribute('aria-selected', String(on));
      tab.tabIndex = on ? 0 : -1;
      document.getElementById(tab.getAttribute('aria-controls')).hidden = !on;
      if (on && focus) tab.focus();
    }
    if (which === 'notifications' && fetch) load(menu);
  }
  async function load(menu) {
    const body = menu.querySelector('.account-panel__body');
    if (!body || body.getAttribute('aria-busy') === 'true') return;
    body.replaceChildren();
    body.setAttribute('aria-busy', 'true');
    try {
      const response = await fetch(page(), { credentials: 'same-origin', headers: { 'HX-Request': 'true' } });
      if (!response.ok || !(response.headers.get('content-type') || '').includes('text/html')) throw new Error('not a page');
      const html = await response.text();
      if (!new DOMParser().parseFromString(html, 'text/html').getElementById('notification-list')) throw new Error('no list');
      htmx.swap(body, html, { swapStyle: 'innerHTML', swapDelay: 0, settleDelay: 0, ignoreTitle: true }, { select: '#notification-list' });
    } catch {
      // The link at the panel's foot still leads to the page.
    } finally {
      body.removeAttribute('aria-busy');
    }
  }
  function start() {
    const nav = document.querySelector('details.account-nav');
    const menu = nav?.querySelector(':scope > .account-menu');
    if (!enabled() || !menu || menu.dataset.enhanced || window.location.pathname.startsWith(page())) return;
    menu.dataset.enhanced = 'account-notifications';
    const avatar = nav.querySelector('.account-nav__avatar');
    if (avatar) avatar.dataset.enhanced = 'account-notifications';

    const notes = document.createElement('div');
    notes.className = 'account-panel account-panel--notifications';
    notes.id = 'account-panel-notifications';
    notes.setAttribute('role', 'tabpanel');
    const body = document.createElement('div');
    body.className = 'account-panel__body';
    const all = document.createElement('a');
    all.className = 'account-panel__all';
    all.href = page();
    all.textContent = t('js-notifications-all');
    notes.append(body, all);

    const links = document.createElement('div');
    links.className = 'account-panel account-panel--links';
    links.id = 'account-panel-links';
    links.setAttribute('role', 'tabpanel');
    links.append(...menu.childNodes);

    const tabs = document.createElement('div');
    tabs.className = 'account-tabs';
    tabs.setAttribute('role', 'tablist');
    tabs.setAttribute('aria-label', t('js-account-tabs'));
    tabs.setAttribute('aria-orientation', 'vertical');
    const tab = (which, label, d, panel) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = `account-tabs__tab account-tabs__tab--${which}`;
      button.dataset.tab = which;
      button.id = `account-tab-${which}`;
      button.setAttribute('role', 'tab');
      button.setAttribute('aria-controls', panel.id);
      button.setAttribute('aria-label', label);
      button.title = label;
      button.append(icon(d));
      panel.setAttribute('aria-labelledby', button.id);
      button.addEventListener('click', () => select(menu, which, false));
      return button;
    };
    tabs.append(
      tab('notifications', t('js-account-notifications'), 'M6 9a6 6 0 0 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9ZM10 20a2 2 0 0 0 4 0', notes),
      tab('links', t('js-account-links'), 'M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8ZM4.5 20a7.5 7.5 0 0 1 15 0', links),
    );
    tabs.addEventListener('keydown', event => {
      const order = ['notifications', 'links'];
      const current = order.indexOf(document.activeElement?.dataset?.tab);
      if (current < 0) return;
      let next = -1;
      if (['ArrowDown', 'ArrowRight'].includes(event.key)) next = (current + 1) % order.length;
      else if (['ArrowUp', 'ArrowLeft'].includes(event.key)) next = (current + order.length - 1) % order.length;
      else if (event.key === 'Home') next = 0;
      else if (event.key === 'End') next = order.length - 1;
      if (next < 0) return;
      event.preventDefault();
      select(menu, order[next], true);
    });
    menu.append(notes, links, tabs);
    select(menu, 'notifications', false, false);
    // Each opening shows the notifications as they are now.
    nav.addEventListener('toggle', () => { if (nav.open) select(menu, 'notifications', false); });
    sync();
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', event => {
    if (event.detail?.target === document.body) start();
    // A notification read in the panel updated the header's link out of band.
    sync();
  });
  if (document.readyState !== 'loading') start();
})();
