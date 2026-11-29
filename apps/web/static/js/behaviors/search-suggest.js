// The search-suggest behavior module (docs/skins.md, "Behavior modules"): as the reader types two characters or more
// into a search field of the header (input.masthead__query), a menu under it lists the threads thread search would
// list first and the members member search would (`/api/suggest`), and a last entry that runs the full search. The
// field becomes a combobox (role="combobox", aria-expanded, aria-controls, aria-activedescendant) over a listbox
// (ul.search-suggest, role="listbox", options with role="option"); Up and Down move through the options, Enter opens
// the one chosen (or runs the search when none is), Escape closes the menu, and so does leaving the field. Requests
// wait for a pause in typing, and an answer to words no longer in the field is dropped. Without JavaScript the field
// is the plain search box.
(() => {
  if (window.gonofBehaviorSearchSuggest) return;
  window.gonofBehaviorSearchSuggest = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('search-suggest');
  const base = () => root.dataset.base || '';
  const WAIT = 250;
  let counter = 0;

  function attach(input) {
    const form = input.closest('form');
    if (!form) return;
    input.dataset.enhanced = 'search-suggest';
    const list = document.createElement('ul');
    list.className = 'search-suggest';
    list.id = `search-suggest-${++counter}`;
    list.setAttribute('role', 'listbox');
    list.setAttribute('aria-label', t('js-suggest-label'));
    list.hidden = true;
    form.classList.add('search-suggest__form');
    form.append(list);
    input.setAttribute('role', 'combobox');
    input.setAttribute('aria-autocomplete', 'list');
    input.setAttribute('aria-expanded', 'false');
    input.setAttribute('aria-controls', list.id);
    input.setAttribute('autocomplete', 'off');
    let timer = 0;
    let asked = '';
    let active = -1;

    const options = () => [...list.querySelectorAll('[role="option"]')];
    function close() {
      list.hidden = true;
      active = -1;
      input.setAttribute('aria-expanded', 'false');
      input.removeAttribute('aria-activedescendant');
    }
    function choose(index) {
      const all = options();
      all.forEach(option => option.setAttribute('aria-selected', 'false'));
      active = all.length ? (index + all.length) % all.length : -1;
      if (active < 0) {
        input.removeAttribute('aria-activedescendant');
        return;
      }
      all[active].setAttribute('aria-selected', 'true');
      input.setAttribute('aria-activedescendant', all[active].id);
      all[active].scrollIntoView({ block: 'nearest' });
    }
    function option(text, href, kind) {
      const item = document.createElement('li');
      item.id = `${list.id}-${list.children.length}`;
      item.className = `search-suggest__option search-suggest__option--${kind}`;
      item.setAttribute('role', 'option');
      item.setAttribute('aria-selected', 'false');
      item.dataset.href = href;
      item.textContent = text;
      if (kind === 'member') item.setAttribute('translate', 'no');
      // The pointer chooses without taking the focus from the field.
      item.addEventListener('mousedown', event => event.preventDefault());
      item.addEventListener('click', () => { window.location.href = href; });
      return item;
    }
    function group(label, items, kind) {
      if (!items.length) return;
      const heading = document.createElement('li');
      heading.className = 'search-suggest__group';
      heading.setAttribute('role', 'presentation');
      heading.textContent = label;
      list.append(heading);
      for (const entry of items) list.append(option(entry.title || entry.name, entry.href, kind));
    }
    function show(answer, q) {
      list.replaceChildren();
      active = -1;
      group(t('js-suggest-threads'), answer.threads || [], 'thread');
      group(t('js-suggest-members'), answer.members || [], 'member');
      if (answer.all) list.append(option(t('js-suggest-all', { q }), answer.all, 'all'));
      list.hidden = false;
      input.setAttribute('aria-expanded', 'true');
      input.removeAttribute('aria-activedescendant');
    }
    async function ask() {
      const q = input.value.trim();
      if ([...q].length < 2) { asked = ''; close(); return; }
      if (q === asked) return;
      asked = q;
      try {
        const response = await fetch(`${base()}/api/suggest?q=${encodeURIComponent(q)}`, { credentials: 'same-origin' });
        if (!response.ok) throw new Error(String(response.status));
        const answer = await response.json();
        // The words changed while the answer was on its way.
        if (input.value.trim() !== q || document.activeElement !== input) return;
        show(answer, q);
      } catch {
        asked = '';
        close();
      }
    }
    input.addEventListener('input', () => {
      clearTimeout(timer);
      timer = setTimeout(ask, WAIT);
    });
    input.addEventListener('keydown', event => {
      if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
        if (list.hidden) return;
        event.preventDefault();
        choose(active + (event.key === 'ArrowDown' ? 1 : -1));
      } else if (event.key === 'Enter' && !list.hidden && active >= 0) {
        event.preventDefault();
        window.location.href = options()[active].dataset.href;
      } else if (event.key === 'Escape' && !list.hidden) {
        event.preventDefault();
        event.stopPropagation();
        close();
      }
    });
    input.addEventListener('blur', close);
    input.addEventListener('focus', () => { if (input.value.trim() === asked && list.children.length) { list.hidden = false; input.setAttribute('aria-expanded', 'true'); } });
  }

  function start() {
    if (!enabled()) return;
    for (const input of document.querySelectorAll('input.masthead__query:not([data-enhanced])')) attach(input);
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', start);
  if (document.readyState !== 'loading') start();
})();
