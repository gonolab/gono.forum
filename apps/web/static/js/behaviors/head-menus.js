// The head-menus behavior module (docs/skins.md, "Behavior modules"): the less used actions of a member's head and a
// board's head fold into a menu, as Discourse keeps them behind a "more" button on a user's page and behind the bell
// of a category. On a member's space (the head with data-profile-head, also inside the user-card module's card), the
// block control and the report link of someone else's head move into a menu after the other actions
// (details.head-menu.head-menu--member, its toggle a "more" button); on a board's page, everything the board head's
// actions hold (follow, hide, block and the note that goes with them) moves into a menu in their place
// (details.head-menu.head-menu--board, its toggle a bell). Each menu's toggle (summary.head-menu__toggle) is named for
// screen readers and holds the items (div.head-menu__items); one menu is open at a time, a click outside or Escape
// closes it, and Escape gives the focus back to its toggle. Without JavaScript the actions stay a row.
(() => {
  if (window.gonofBehaviorHeadMenus) return;
  window.gonofBehaviorHeadMenus = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('head-menus');
  const SVG = 'http://www.w3.org/2000/svg';
  const DOTS = ['M5 12h.01', 'M12 12h.01', 'M19 12h.01'];
  const BELL = ['M6 9a6 6 0 0 1 12 0c0 6 2.5 7.5 2.5 7.5h-17S6 15 6 9Z', 'M10 20a2 2 0 0 0 4 0'];

  function icon(paths, width) {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [name, value] of [['viewBox', '0 0 24 24'], ['fill', 'none'], ['stroke', 'currentColor'], ['stroke-width', width], ['stroke-linecap', 'round'], ['stroke-linejoin', 'round'], ['aria-hidden', 'true'], ['focusable', 'false']]) svg.setAttribute(name, value);
    for (const d of paths) {
      const path = document.createElementNS(SVG, 'path');
      path.setAttribute('d', d);
      svg.append(path);
    }
    return svg;
  }
  function menu(kind, label, paths, width) {
    const details = document.createElement('details');
    details.className = `head-menu head-menu--${kind}`;
    const summary = document.createElement('summary');
    summary.className = 'head-menu__toggle';
    summary.setAttribute('aria-label', label);
    summary.title = label;
    summary.append(icon(paths, width));
    const items = document.createElement('div');
    items.className = 'head-menu__items';
    details.append(summary, items);
    details.addEventListener('toggle', () => {
      if (!details.open) return;
      for (const other of document.querySelectorAll('details.head-menu[open]')) if (other !== details) other.open = false;
    });
    return { details, items };
  }

  function fold(scope) {
    if (!enabled() || !scope.querySelectorAll) return;
    for (const actions of scope.querySelectorAll('[data-profile-head] .profile__actions:not([data-enhanced])')) {
      const moved = [...actions.querySelectorAll(':scope > .social-control[action$="/block"], :scope > a[href*="target_type=profile"]')];
      actions.dataset.enhanced = 'head-menus';
      if (!moved.length) continue;
      const { details, items } = menu('member', t('js-head-menu-member'), DOTS, '3');
      items.append(...moved);
      actions.append(details);
    }
    for (const actions of scope.querySelectorAll('.board-head__actions:not([data-enhanced])')) {
      actions.dataset.enhanced = 'head-menus';
      if (!actions.children.length) continue;
      const { details, items } = menu('board', t('js-head-menu-board'), BELL, '1.8');
      items.append(...actions.childNodes);
      actions.append(details);
    }
  }

  document.addEventListener('gonof:ready', () => fold(document));
  document.addEventListener('gonof:swap', () => fold(document));
  document.addEventListener('click', event => {
    for (const details of document.querySelectorAll('details.head-menu[open]')) if (!details.contains(event.target)) details.open = false;
  });
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape' || event.defaultPrevented) return;
    const details = event.target.closest?.('details.head-menu[open]');
    if (!details) return;
    details.open = false;
    details.querySelector(':scope > summary')?.focus();
  });
  if (document.readyState !== 'loading') fold(document);
})();
