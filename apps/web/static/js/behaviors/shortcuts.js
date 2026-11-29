// The shortcuts behavior module (docs/skins.md, "Behavior modules"): keyboard shortcuts, as Discourse has them. On a
// thread list j and k select the next and previous thread (the row gets data-shortcut-selected and comes into view),
// and o or Enter opens it; on a thread page j and k move between the floors the same way, and r opens the reply box.
// Everywhere / opens the search (the header's search box, or the compact header's search panel), g then h goes to the
// home page, g then c to the forum directory, and ? opens a dialog (dialog.shortcuts-help) that lists them. Keys
// typed into a field, with a modifier (Shift aside, for ?), or while a dialog or menu is open do nothing.
(() => {
  if (window.gonofBehaviorShortcuts) return;
  window.gonofBehaviorShortcuts = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('shortcuts');
  const base = () => root.dataset.base || '';
  const KEYS = [
    ['j', 'js-shortcuts-next'],
    ['k', 'js-shortcuts-previous'],
    ['o', 'js-shortcuts-open'],
    ['r', 'js-shortcuts-reply'],
    ['/', 'js-shortcuts-search'],
    ['g h', 'js-shortcuts-home'],
    ['g c', 'js-shortcuts-boards'],
    ['?', 'js-shortcuts-help'],
  ];
  let pending = '';
  let pendingTimer = 0;
  let dialog = null;

  // The items j and k move through: the thread rows of a list, or the floors of a thread.
  function items() {
    const rows = [...document.querySelectorAll('.rows--topics > .rows__item[data-thread-id]')];
    if (rows.length) return rows;
    return [...document.querySelectorAll('.floor[id^="floor-"]')].filter(floor => floor.offsetParent !== null);
  }
  function selected() {
    return document.querySelector('[data-shortcut-selected]');
  }
  function select(step) {
    const list = items();
    if (!list.length) return;
    const current = selected();
    let index = current ? list.indexOf(current) : -1;
    if (index < 0) {
      // The first item showing under the header.
      const top = document.querySelector('.masthead')?.getBoundingClientRect().bottom || 0;
      index = Math.max(0, list.findIndex(item => item.getBoundingClientRect().bottom > top + 8));
    } else {
      index = Math.max(0, Math.min(list.length - 1, index + step));
    }
    const next = list[index];
    current?.removeAttribute('data-shortcut-selected');
    next.setAttribute('data-shortcut-selected', '');
    next.scrollIntoView({ block: next.matches('.floor') ? 'start' : 'nearest' });
  }
  function open() {
    const link = selected()?.querySelector('.row-title');
    if (link) link.click();
  }
  function reply() {
    if (!document.getElementById('reply-editor')) return;
    const link = document.createElement('a');
    link.href = `${location.pathname}${location.search}#reply-editor`;
    link.hidden = true;
    document.body.append(link);
    link.click();
    link.remove();
    document.querySelector('#reply-editor textarea')?.focus();
  }
  function search() {
    const find = document.querySelector('details.masthead__find');
    if (find) find.open = true;
    const field = document.querySelector('input.masthead__query');
    field?.focus();
    field?.select();
  }
  function go(path) {
    const link = document.createElement('a');
    link.href = `${base()}${path}`;
    link.hidden = true;
    document.body.append(link);
    link.click();
    link.remove();
  }
  function help() {
    if (!dialog) {
      dialog = document.createElement('dialog');
      dialog.className = 'shortcuts-help';
      dialog.dataset.enhanced = 'shortcuts';
      dialog.setAttribute('aria-labelledby', 'shortcuts-help-title');
      const title = document.createElement('h2');
      title.id = 'shortcuts-help-title';
      title.className = 'shortcuts-help__title';
      title.textContent = t('js-shortcuts-title');
      const list = document.createElement('dl');
      list.className = 'shortcuts-help__list';
      for (const [keys, label] of KEYS) {
        const term = document.createElement('dt');
        for (const [i, key] of keys.split(' ').entries()) {
          if (i) term.append(' ');
          const kbd = document.createElement('kbd');
          kbd.textContent = key;
          term.append(kbd);
        }
        const detail = document.createElement('dd');
        detail.textContent = t(label);
        list.append(term, detail);
      }
      const close = document.createElement('button');
      close.type = 'button';
      close.className = 'button button--small button--secondary shortcuts-help__close';
      close.textContent = t('js-shortcuts-close');
      close.addEventListener('click', () => dialog.close());
      dialog.addEventListener('click', event => { if (event.target === dialog) dialog.close(); });
      dialog.append(title, list, close);
      document.body.append(dialog);
    }
    if (!dialog.open) dialog.showModal();
  }
  function busy(event) {
    const target = event.target instanceof Element ? event.target : null;
    if (target?.closest('input, textarea, select, [contenteditable]:not([contenteditable="false"])')) return true;
    if (document.querySelector('dialog[open]')) return true;
    return !!target?.closest('details[open]');
  }

  document.addEventListener('keydown', event => {
    if (!enabled() || event.defaultPrevented || event.isComposing || event.ctrlKey || event.metaKey || event.altKey) return;
    if (busy(event)) return;
    // Shift with the slash key is ? on most layouts, whatever the key reports.
    const key = event.shiftKey && event.code === 'Slash' ? '?' : event.key;
    if (pending === 'g') {
      pending = '';
      clearTimeout(pendingTimer);
      if (key === 'h') { event.preventDefault(); go('/'); }
      else if (key === 'c') { event.preventDefault(); go('/forums'); }
      return;
    }
    if (event.shiftKey && key !== '?') return;
    switch (key) {
      case 'j': event.preventDefault(); select(1); break;
      case 'k': event.preventDefault(); select(-1); break;
      case 'o': event.preventDefault(); open(); break;
      case 'Enter':
        if (selected()?.matches('.rows__item') && document.activeElement === document.body) { event.preventDefault(); open(); }
        break;
      case 'r': if (document.getElementById('reply-editor')) { event.preventDefault(); reply(); } break;
      case '/': event.preventDefault(); search(); break;
      case '?': event.preventDefault(); help(); break;
      case 'g':
        pending = 'g';
        clearTimeout(pendingTimer);
        pendingTimer = setTimeout(() => { pending = ''; }, 1500);
        break;
      default: break;
    }
  });
  document.addEventListener('gonof:swap', event => {
    if (event.detail?.target !== document.body) return;
    dialog = null;
    pending = '';
  });
})();
