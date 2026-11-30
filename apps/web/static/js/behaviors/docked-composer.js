// The docked-composer behavior module (docs/skins.md, "Behavior modules"): on thread pages where the reader can
// reply, the reply box leaves the end of the page and docks at the bottom of the window, so a reply can be written
// while reading any floor. Without it the reply box stays inline at the end of the page. <html data-composer-dock>
// says whether it is "open" or "closed"; the reply box keeps its place in the markup, so the editor (composer.js) and
// the forms work as before.
//
// The docked box (data-composer-box) opens with a head (div.composer-dock__head): the box's title, what the reply
// answers (span.composer-dock__target: the thread's title, or "@name #4" for a floor's Reply) and two buttons, one
// that makes the box take the window's height (button.composer-dock__full, aria-pressed; <html data-composer-full>)
// and one that closes it (button.composer-dock__collapse). Above the head a grip (div.composer-dock__grip,
// role="separator") drags or, with the arrow keys, sizes the text field; the height is kept for the next box in this
// browser. A Cancel button (button.composer-dock__cancel) follows the form's own buttons: it closes the box and, when
// the box holds words, first asks whether to discard them. The skin's option `preview` (docs/skins.md, "Behavior
// modules") says when opening the box turns the editor's preview on: `on` always, `wide` above 900px (Ledger, which
// lays the preview beside the field there), `off` never; without it, where the skin sets `--composer-preview: beside`
// on the box.
//
// While the box is closed a bar at the bottom of the window (div.composer-dock) holds a button that opens it; while it
// is open the bar is hidden. Opening focuses the text field; Escape in the box closes it and gives focus back to what
// opened it (the bar's button where the skin shows it), unless the editor used it to close its menu or leave full
// screen. Links to the reply box on the page (the thread head's Reply) open it, a page opened at #reply-editor (Reply
// and Quote on a floor) starts with it open, and a published reply closes it. A skin may hide the bar while the box is
// closed (as Ledger does, so that only the Reply buttons open it). <html data-composer-draft> is set while the text
// field holds words, so such a skin can keep the bar for an unfinished reply.
//
// On pages without a reply box, the new-thread links (a[data-compose-entry]) open the form of the new-thread page in
// a box docked the same way (section#thread-editor), as Discourse writes a new topic over the page it was started
// from; the editor script is loaded for it when the page has none. If that page cannot be read (a visitor sent to log
// in, an error), the link is followed as before.
(() => {
  const module = window.gonofModule?.('docked-composer', { start: (scope, { reason }) => { if (reason === 'ready') start(); } });
  if (!module) return;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = module.enabled;
  const base = () => root.dataset.base || '';
  const HEIGHT_KEY = 'gonof:composer-field';
  const SVG = 'http://www.w3.org/2000/svg';
  let dock = null;
  let started = null;
  // What had focus when the box opened, for closing while the bar is hidden.
  let opener = null;
  let loading = null;

  const replyBox = () => document.getElementById('reply-editor');
  const field = () => dock?.box.querySelector('form[data-composer] textarea[name="body"]');
  const isOpen = () => root.getAttribute('data-composer-dock') === 'open';

  function icon(paths) {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [name, value] of [['viewBox', '0 0 24 24'], ['fill', 'none'], ['stroke', 'currentColor'], ['stroke-width', '1.8'], ['stroke-linecap', 'round'], ['stroke-linejoin', 'round'], ['aria-hidden', 'true'], ['focusable', 'false']]) svg.setAttribute(name, value);
    for (const d of paths) {
      const path = document.createElementNS(SVG, 'path');
      path.setAttribute('d', d);
      svg.append(path);
    }
    return svg;
  }
  // Whether opening the box turns the preview on: the skin's option, else its `--composer-preview` on the box.
  function previewOnOpen() {
    const option = module.options().preview;
    if (option === 'on') return true;
    if (option === 'wide') return matchMedia('(min-width: 901px)').matches;
    if (option === 'off') return false;
    return getComputedStyle(dock.box).getPropertyValue('--composer-preview').trim() === 'beside';
  }
  function draft() {
    const form = dock?.box.querySelector('form[data-composer]');
    const words = !!field()?.value.trim() || !!form?.elements.title?.value?.trim();
    root.toggleAttribute('data-composer-draft', words);
    return words;
  }

  // The field's height: a number of pixels kept in this browser, or none for the editor's own.
  function storedHeight() {
    try { return Number(localStorage.getItem(HEIGHT_KEY)) || 0; } catch { return 0; }
  }
  function setHeight(px, keep) {
    const area = field();
    if (!area || !dock) return;
    const fixed = dock.box.getBoundingClientRect();
    const sticky = parseFloat(getComputedStyle(root).getPropertyValue('--sticky-top')) || 0;
    // The box may grow until its top reaches the header.
    const max = Math.max(120, area.offsetHeight + fixed.top - sticky - 12);
    const value = Math.round(Math.min(max, Math.max(120, px)));
    root.style.setProperty('--composer-field', `${value}px`);
    dock.grip.setAttribute('aria-valuenow', String(value));
    dock.grip.setAttribute('aria-valuemax', String(Math.round(max)));
    if (keep) { try { localStorage.setItem(HEIGHT_KEY, String(value)); } catch { /* Kept for this page only. */ } }
  }
  function setFull(full) {
    if (!dock) return;
    const area = field();
    if (full && area) {
      dock.before = area.offsetHeight;
      root.setAttribute('data-composer-full', '');
      // As tall as the window allows: setHeight stops at the header.
      setHeight(10000, false);
    } else {
      const was = root.hasAttribute('data-composer-full');
      root.removeAttribute('data-composer-full');
      if (was && dock.before) setHeight(dock.before, false);
    }
    dock.full.setAttribute('aria-pressed', String(full));
    const label = full ? t('js-dock-full-exit') : t('js-dock-full');
    dock.full.setAttribute('aria-label', label);
    dock.full.title = label;
  }

  function setOpen(open, focus) {
    if (!dock) return;
    const was = isOpen();
    if (open && !was) {
      const active = document.activeElement;
      opener = active instanceof HTMLElement && active !== document.body && !dock.box.contains(active) ? active : null;
    }
    draft();
    if (!open) setFull(false);
    root.setAttribute('data-composer-dock', open ? 'open' : 'closed');
    dock.button.setAttribute('aria-expanded', String(open));
    if (open) {
      target();
      if (storedHeight()) setHeight(storedHeight(), false);
      else dock.grip.setAttribute('aria-valuenow', String(field()?.offsetHeight || 0));
      // The preview beside the field, where the skin lays it there: on at the first opening, then as the reader leaves it.
      if (!dock.previewed && previewOnOpen()) {
        const control = dock.box.querySelector('[data-editor-action="preview"]');
        if (control) {
          dock.previewed = true;
          if (control.getAttribute('aria-pressed') !== 'true') control.click();
        }
      }
    }
    // A new thread's empty title first.
    if (open && focus) (dock.box.querySelector('form[data-composer] input[name="title"]:invalid') || field())?.focus();
    if (!open && focus) {
      // The bar's button where the skin shows it while closed, else what opened the box.
      if (dock.button.getClientRects().length) dock.button.focus();
      else if (opener?.isConnected && opener.getClientRects().length) opener.focus();
      else document.getElementById('main')?.focus({ preventScroll: true });
    }
  }

  // What the reply answers: a floor's author and number when the form replies to one, else the thread's title.
  function target() {
    if (!dock?.target) return;
    const form = dock.box.querySelector('form[data-composer]');
    const pid = Number(form?.elements.reply_to_pid?.value) || 0;
    let text = document.getElementById('thread-title')?.textContent.trim() || '';
    if (pid > 0) {
      const link = [...document.querySelectorAll('.floor a.floor__action--reply[href*="reply_to="]')].find(a => new URL(a.href, location.href).searchParams.get('reply_to') === String(pid));
      const floor = link?.closest('.floor');
      const name = floor?.querySelector('.row-author')?.textContent.trim();
      const number = floor?.id.match(/^floor-(\d+)$/)?.[1];
      if (name && number) text = t('js-dock-target-floor', { name, number });
    }
    dock.target.lastElementChild.textContent = text;
    dock.target.hidden = !text;
  }

  function cancel() {
    if (!dock) return;
    if (draft()) {
      if (!window.confirm(t('js-dock-discard'))) return;
      const form = dock.box.querySelector('form[data-composer]');
      for (const control of [field(), form?.elements.title]) {
        if (!control || control.type === 'hidden') continue;
        control.value = '';
        control.dispatchEvent(new Event('input', { bubbles: true }));
      }
    }
    setOpen(false, true);
  }

  function stop() {
    dock?.bar.remove();
    dock = null;
    opener = null;
    root.removeAttribute('data-composer-dock');
    root.removeAttribute('data-composer-draft');
    root.removeAttribute('data-composer-full');
    root.style.removeProperty('--composer-field');
  }

  // Docks `box` (the reply box or the new-thread box) behind a bar, with the head, the grip and the Cancel button.
  function setup(box, kind) {
    box.setAttribute('data-composer-box', kind);
    const bar = document.createElement('div');
    bar.className = 'composer-dock';
    bar.dataset.composerDock = '';
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'button composer-dock__toggle';
    button.setAttribute('aria-controls', box.id);
    const label = document.createElement('span');
    label.textContent = kind === 'thread' ? t('js-dock-open-thread') : t('js-dock-open');
    button.append(label);
    bar.append(button);
    document.body.append(bar);

    const grip = document.createElement('div');
    grip.className = 'composer-dock__grip';
    grip.tabIndex = 0;
    grip.setAttribute('role', 'separator');
    grip.setAttribute('aria-orientation', 'horizontal');
    grip.setAttribute('aria-label', t('js-dock-resize'));
    grip.setAttribute('aria-valuemin', '120');
    const head = document.createElement('div');
    head.className = 'composer-dock__head';
    const title = box.querySelector(':scope > .reply-box__title');
    const target = document.createElement('span');
    target.className = 'composer-dock__target';
    target.hidden = true;
    target.append(icon(['M9 14 4 9l5-5', 'M4 9h10.5a5.5 5.5 0 0 1 0 11H11']), document.createElement('span'));
    const controls = document.createElement('div');
    controls.className = 'composer-dock__controls';
    const full = document.createElement('button');
    full.type = 'button';
    full.className = 'composer-dock__full';
    full.setAttribute('aria-pressed', 'false');
    full.append(icon(['M15 3h6v6', 'M9 21H3v-6', 'M21 3l-7 7', 'M3 21l7-7']));
    const collapse = document.createElement('button');
    collapse.type = 'button';
    collapse.className = 'composer-dock__collapse';
    collapse.setAttribute('aria-label', t('js-dock-close'));
    collapse.title = t('js-dock-close');
    collapse.setAttribute('aria-controls', box.id);
    collapse.append(icon(['M6 9l6 6 6-6']));
    controls.append(full, collapse);
    if (title) head.append(title);
    head.append(target, controls);
    box.prepend(grip, head);
    const actions = box.querySelector('form[data-composer] .form-actions');
    let cancelButton = null;
    if (actions) {
      cancelButton = document.createElement('button');
      cancelButton.type = 'button';
      cancelButton.className = 'button button--secondary composer-dock__cancel';
      cancelButton.textContent = t('js-dock-cancel');
      actions.append(cancelButton);
    }
    dock = { bar, button, box, grip, head, target: kind === 'reply' ? target : null, full, collapse, before: 0, previewed: false };
    setFull(false);

    button.addEventListener('click', () => setOpen(!isOpen(), true));
    collapse.addEventListener('click', () => setOpen(false, true));
    full.addEventListener('click', () => setFull(full.getAttribute('aria-pressed') !== 'true'));
    cancelButton?.addEventListener('click', cancel);
    grip.addEventListener('pointerdown', event => {
      const area = field();
      if (!area || event.button !== 0) return;
      event.preventDefault();
      grip.setPointerCapture(event.pointerId);
      const startY = event.clientY;
      const startHeight = area.offsetHeight;
      root.removeAttribute('data-composer-full');
      dock.full.setAttribute('aria-pressed', 'false');
      const move = moved => setHeight(startHeight + startY - moved.clientY, false);
      const end = ended => {
        grip.removeEventListener('pointermove', move);
        grip.removeEventListener('pointerup', end);
        grip.removeEventListener('pointercancel', end);
        setHeight(startHeight + startY - ended.clientY, true);
      };
      grip.addEventListener('pointermove', move);
      grip.addEventListener('pointerup', end);
      grip.addEventListener('pointercancel', end);
    });
    grip.addEventListener('keydown', event => {
      const area = field();
      if (!area) return;
      const steps = { ArrowUp: 24, ArrowDown: -24, PageUp: 120, PageDown: -120, Home: -10000, End: 10000 };
      if (!(event.key in steps)) return;
      event.preventDefault();
      setHeight(area.offsetHeight + steps[event.key], true);
    });
  }

  function start() {
    if (started === document.body) return;
    started = document.body;
    stop();
    // Only where the reply box holds the editor: locked threads and visitors who cannot reply keep the notice inline.
    const box = replyBox();
    if (!enabled() || !box?.querySelector('form[data-composer] textarea')) return;
    setup(box, 'reply');
    // Opened at the reply box (a floor's Reply or Quote), or with a reply or quote under way: start open.
    const context = !!box.querySelector('.editor__context') || location.hash === '#reply-editor';
    setOpen(context, false);
  }

  // The editor script, for a page that did not load it.
  function editorScript() {
    if (window.gonofComposerInitialized) return Promise.resolve();
    if (loading) return loading;
    const version = (document.querySelector('script[src*="/static/js/site.js"]')?.src.match(/[?&]v=([^&]+)/) || [])[1];
    loading = new Promise((resolve, reject) => {
      const script = document.createElement('script');
      script.src = `${base()}/static/js/composer.js${version ? `?v=${version}` : ''}`;
      script.onload = () => resolve();
      script.onerror = () => { loading = null; reject(new Error('no editor')); };
      document.head.append(script);
    });
    return loading;
  }

  // A new-thread link on a page without a reply box: the new-thread page's form in a docked box.
  async function newThread(link) {
    if (dock?.box.id === 'thread-editor') { setOpen(true, true); return; }
    const response = await fetch(link.href, { credentials: 'same-origin' });
    const url = new URL(response.url);
    if (!response.ok || response.redirected || !/^\/new(\/[^/]+)?$/.test(url.pathname.slice(base().length)) || !(response.headers.get('content-type') || '').includes('text/html')) throw new Error('not the editor');
    const html = await response.text();
    const page = new DOMParser().parseFromString(html, 'text/html');
    if (!page.querySelector('form[data-composer] textarea[name="body"]')) throw new Error('no form');
    await editorScript();
    const box = document.createElement('section');
    box.className = 'reply-box thread-editor';
    box.id = 'thread-editor';
    box.setAttribute('aria-labelledby', 'thread-editor-title');
    const title = document.createElement('h3');
    title.className = 'reply-box__title';
    title.id = 'thread-editor-title';
    title.textContent = page.querySelector('.editor-page__title')?.textContent.trim() || link.textContent.trim();
    const body = document.createElement('div');
    body.className = 'thread-editor__body';
    box.append(title, body);
    (document.getElementById('main') || document.body).append(box);
    // htmx.swap processes the form's hx- attributes and fires htmx:afterSwap, on which composer.js mounts it.
    htmx.swap(body, html, { swapStyle: 'innerHTML', swapDelay: 0, settleDelay: 0, ignoreTitle: true }, { select: 'form[data-composer]' });
    // A published thread answers with HX-Redirect and a failed one takes the whole page (posting.rs, failure); the
    // form's own target is the new-thread page's.
    box.querySelector('form[data-composer]')?.setAttribute('hx-target', '#thread-editor');
    // The title's label as its placeholder, for a skin that shows the field without the label.
    const titleField = box.querySelector('input[name="title"]');
    if (titleField && !titleField.placeholder) titleField.placeholder = box.querySelector(`label[for="${titleField.id}"]`)?.textContent.trim() || '';
    setup(box, 'thread');
    setOpen(true, true);
  }

  document.addEventListener('click', event => {
    if (!enabled() || event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const link = event.target instanceof Element ? event.target.closest('a[href]') : null;
    if (!link || (dock && dock.box.contains(link))) return;
    const url = new URL(link.href, location.href);
    if (dock && url.hash === '#reply-editor' && url.pathname === location.pathname && url.search === location.search && dock.box.id === 'reply-editor') {
      event.preventDefault();
      setOpen(true, true);
      return;
    }
    if (!link.hasAttribute('data-compose-entry') || url.origin !== location.origin || replyBox()?.querySelector('form[data-composer]')) return;
    if (!/^\/new(\/[^/]+)?$/.test(url.pathname.slice(base().length)) || location.pathname.slice(base().length).startsWith('/new')) return;
    event.preventDefault();
    newThread(link).catch(() => { location.assign(link.href); });
  });
  document.addEventListener('keydown', event => {
    if (!dock || event.key !== 'Escape' || event.defaultPrevented || !isOpen()) return;
    // The editor handles Escape first: one that closed its menu (emoji, mentions) or left full screen comes here
    // with defaultPrevented set.
    const target = event.target instanceof Element ? event.target : null;
    if (!target) return;
    if (dock.box.contains(target) || target.closest('[data-composer-dock]')) setOpen(false, true);
  });
  addEventListener('hashchange', () => { if (dock?.box.id === 'reply-editor' && location.hash === '#reply-editor') setOpen(true, true); });
  document.addEventListener('input', event => {
    if (dock && event.target instanceof Element && dock.box.contains(event.target)) draft();
  });
  // The server says a reply was published after swapping in the new floors (posting.rs, HX-Trigger-After-Swap).
  document.addEventListener('composer:published', () => setOpen(false, false));
  // A boosted navigation docks the new page's box, or undocks where the new page does not load the module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) { started = null; start(); } });
})();
