// The list-menus behavior module (docs/skins.md, "Behavior modules"): in a thread list's toolbar, the sort tabs and the
// category tabs (each a nav.tabs in .list-toolbar__filters) each fold into a menu, a disclosure whose toggle names
// the menu and the item chosen in it ("Sort threads: Newest replies") and shows the chosen item, or the menu's name
// while none is chosen (no category). The links stay the links they were, so choosing one loads the page as before.
// One menu is open at a time; a click outside it or Escape closes it, and Escape returns the focus to its toggle.
// Without JavaScript, or under a skin without the module, the tabs stay a row.
(() => {
  if (window.gonofBehaviorListMenus) return;
  window.gonofBehaviorListMenus = true;
  const root = document.documentElement;
  const NAME = 'list-menus';
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes(NAME);
  const menus = () => document.querySelectorAll(`details.list-menu[data-enhanced="${NAME}"]`);

  function fold() {
    if (!enabled()) return;
    for (const nav of document.querySelectorAll('.list-toolbar__filters > nav.tabs')) {
      const name = nav.getAttribute('aria-label') || '';
      const current = nav.querySelector('.tabs__item[aria-current]');
      const menu = document.createElement('details');
      menu.className = 'list-menu';
      menu.dataset.enhanced = NAME;
      if (current) menu.dataset.chosen = '';
      const toggle = document.createElement('summary');
      toggle.className = 'list-menu__toggle';
      toggle.textContent = current ? current.textContent.trim() : name;
      if (current) toggle.setAttribute('aria-label', t('js-list-menu', { menu: name, current: current.textContent.trim() }));
      nav.replaceWith(menu);
      nav.classList.add('list-menu__items');
      menu.append(toggle, nav);
      menu.addEventListener('toggle', () => {
        if (!menu.open) return;
        for (const other of menus()) if (other !== menu) other.open = false;
      });
    }
    for (const filters of document.querySelectorAll('.list-toolbar__filters:has(> .list-menu)')) {
      filters.dataset.enhanced = NAME;
    }
  }

  document.addEventListener('gonof:ready', fold);
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) fold(); });
  document.addEventListener('click', event => {
    for (const menu of menus()) if (menu.open && !menu.contains(event.target)) menu.open = false;
  });
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape' || event.defaultPrevented) return;
    const menu = event.target.closest?.(`details.list-menu[open][data-enhanced="${NAME}"]`);
    if (!menu) return;
    menu.open = false;
    menu.querySelector(':scope > summary')?.focus();
  });
  if (document.readyState !== 'loading') fold();
})();
