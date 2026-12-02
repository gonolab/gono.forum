(() => {
  if (window.gonofInitialized) return;
  window.gonofInitialized = true;
  document.documentElement.dataset.js = 'true';
  document.addEventListener('htmx:configRequest', event => { const nonce = document.querySelector('meta[name=csp-nonce]')?.content; if (nonce) event.detail.headers['X-CSP-Nonce'] = nonce; });
  // Interface text comes from /static/i18n/<language>.js, loaded just before this file (docs/architecture.md,
  // "Languages"); pages without it show the keys.
  const t = (name, args) => (window.gonofT ? window.gonofT(name, args) : name);
  window.gonofText = t;
  const key = 'gonof-theme';
  let theme = 'system';
  try { theme = localStorage.getItem(key) || 'system'; } catch {}
  function applyTheme() {
    if (theme === 'light' || theme === 'dark') document.documentElement.dataset.theme = theme;
    else document.documentElement.removeAttribute('data-theme');
    for (const button of document.querySelectorAll('[data-close-menu]')) button.hidden = false;
    const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
    for (const button of document.querySelectorAll('[data-theme-toggle]')) {
      button.hidden = false;
      if (still) for (const svg of button.querySelectorAll('svg')) svg.pauseAnimations?.();
      const label = t(theme === 'light' || theme === 'dark' ? `js-theme-${theme}` : 'js-theme-system');
      button.setAttribute('aria-label', label);
      button.title = t('js-theme-title', { label });
    }
  }
  applyTheme();
  document.addEventListener('DOMContentLoaded', applyTheme);
  document.addEventListener('htmx:afterSwap', applyTheme);
  // The reading position is written into the address while scrolling (see the floor tracking at the end of the
  // file) and used directly when switching views.
  // The switch link sits at the top of the page, so readers must scroll back up to click it; judging the visible
  // floor only at the moment of the click would always give floor 1. The cross-page mapping is written by the
  // server in data-alternate-href.
  function readingFloor() {
    // Without an anchor this must yield null: an empty string is not nullish, so ?. would not short-circuit and
    // would throw on the following property.
    const fromHash = location.hash ? document.getElementById(location.hash.slice(1)) : null;
    return fromHash?.dataset.alternateHref ? fromHash : null;
  }
  document.addEventListener('click', (event) => {
    const switchLink = event.target.closest('[data-view-switch]');
    // When the floor cannot be found, keep the server-rendered href, falling back to the first page of the other
    // view.
    if (switchLink) {
      const floor = readingFloor();
      if (floor?.dataset.alternateHref) switchLink.href = floor.dataset.alternateHref;
    }
    if (event.target.closest('[data-theme-toggle]')) {
      theme = { system: 'light', light: 'dark', dark: 'system' }[theme] || 'system';
      try { localStorage.setItem(key, theme); } catch {}
      applyTheme();
    }
    const menu = document.querySelector('.mobile-nav');
    if (menu && (event.target === menu || event.target.closest('[data-close-menu]') || event.target.closest('.drawer__link') || !menu.contains(event.target))) {
      const restoreFocus = menu.open && (event.target === menu || event.target.closest('[data-close-menu]'));
      menu.open = false;
      if (restoreFocus) menu.querySelector('summary').focus();
    }
  });
  // The drawer is the navigation from 900px down, and from 1099px down beside side navigation, where the side
  // navigation folds into it, and at every width on a page that leaves the side column out (data-side-folded,
  // docs/skins.md, "Side navigation").
  const drawerShown = () => document.documentElement.hasAttribute('data-side-folded')
    || matchMedia(document.documentElement.dataset.nav === 'side' ? '(max-width: 1099px)' : '(max-width: 900px)').matches;
  // While the drawer is open as the navigation, the page it covers is inert: every sibling of the drawer's ancestors
  // up to <body> (the rest of the header, the main region, the footer), so screen readers and Tab stay in the drawer.
  // Its own toggle stays reachable. Only the elements made inert here are released again, when the drawer closes,
  // the window grows past the drawer's width, or a boosted navigation brings a new page.
  let covered = [];
  function syncDrawerInert() {
    const menu = document.querySelector('.mobile-nav');
    if (!menu?.open || !drawerShown()) {
      for (const element of covered) element.inert = false;
      covered = [];
      return;
    }
    if (covered.length) return;
    for (let node = menu; node !== document.body && node.parentElement; node = node.parentElement) {
      for (const sibling of node.parentElement.children) {
        if (sibling === node || sibling.inert) continue;
        sibling.inert = true;
        covered.push(sibling);
      }
    }
  }
  document.addEventListener('toggle', event => {
    const menu = event.target;
    if (!menu.matches?.('.mobile-nav') || !menu.isConnected) return;
    syncDrawerInert();
    if (menu.open && drawerShown()) menu.querySelector('[data-close-menu]').focus();
  }, true);
  addEventListener('resize', syncDrawerInert);
  document.addEventListener('htmx:afterSwap', syncDrawerInert);
  document.addEventListener('keydown', (event) => {
    const menu = document.querySelector('.mobile-nav[open]');
    if (event.key === 'Tab' && menu && drawerShown()) {
      const controls = [...menu.querySelectorAll('.drawer a[href], .drawer button')].filter(element => !element.disabled && element.getClientRects().length);
      const first = controls[0], last = controls[controls.length - 1];
      if (first && (!controls.includes(document.activeElement) || (event.shiftKey && document.activeElement === first) || (!event.shiftKey && document.activeElement === last))) {
        event.preventDefault();
        (event.shiftKey ? last : first).focus();
      }
    }
    if (event.key === 'Escape') {
      if (menu) { menu.open = false; menu.querySelector('summary').focus(); }
    }
  });
  document.addEventListener('htmx:beforeSwap', event => {
    const detail = event.detail;
    if (!detail?.boosted || detail.target !== document.body) return;
    const status = detail.xhr?.status;
    if (status < 400 || status > 599) return;
    const contentType = detail.xhr.getResponseHeader('Content-Type') || '';
    const html = detail.serverResponse;
    if (!/^text\/html(?:\s*;|\s*$)/i.test(contentType) || typeof html !== 'string') return;
    if (!/^\s*(?:<!doctype\s+html[^>]*>\s*)?<html(?:\s|>)/i.test(html) || !/<\/html\s*>\s*$/i.test(html)) return;
    // Full error pages are updated together with the identity state; fragments and non-HTML errors keep the
    // original behavior.
    detail.shouldSwap = true;
  });
  // After hx-boost swaps the whole body, the document title changes but screen readers do not announce it, and the
  // Tab starting point stays at the old position.
  // Move focus to the #main that the skip link already targets, matching full-page navigation; preventScroll keeps
  // the scrolling and floor positioning of navigation.js, otherwise returning to a list page would pull it back to
  // the top.
  document.addEventListener('htmx:afterSettle', event => {
    const detail = event.detail;
    if (!detail?.boosted || detail.target !== document.body) return;
    document.getElementById('main')?.focus({ preventScroll: true });
  });
  function revealInviteCopy() {
    for (const button of document.querySelectorAll('[data-invite-copy]')) button.hidden = false;
  }
  document.addEventListener('DOMContentLoaded', revealInviteCopy);
  document.addEventListener('htmx:afterSwap', revealInviteCopy);
  document.addEventListener('click', async event => {
    if (!(event.target instanceof Element)) return;
    const account = document.querySelector('.account-nav');
    if (account && !account.contains(event.target)) account.open = false;
    const button = event.target.closest('[data-invite-copy]');
    if (!button) return;
    const row = button.closest('[data-invite-id]');
    const code = row.querySelector('[data-invite-code]');
    const status = row.querySelector('[data-invite-copy-status]');
    try { await navigator.clipboard.writeText(code.textContent); status.textContent = t('js-copy-done'); }
    catch {
      const range = document.createRange(); range.selectNodeContents(code);
      const selection = window.getSelection(); selection.removeAllRanges(); selection.addRange(range);
      status.textContent = t('js-copy-selected');
    }
  });
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape') return;
    const account = document.querySelector('.account-nav[open]');
    if (account) { account.open = false; account.querySelector('summary').focus(); }
  });

// A boosted navigation swaps the body and merges the head but keeps <html>, whose attributes carry the skin, palette
// and avatar shape the stylesheets select on (docs/skins.md, "Frame"). Take them from the new page in the same tick
// as head-support adds its skin stylesheet, so a page with another skin (such as /manage/skins, which always uses
// the default) never pairs one skin's stylesheet with another's palette name. The language and direction come along:
// the site language may have changed since this page loaded, and screen readers read the page in <html lang>.
const frameAttributes = ['lang', 'dir', 'data-skin', 'data-skin-source', 'data-palette', 'data-nav', 'data-header-boards', 'data-header', 'data-avatar-shape', 'data-behaviors', 'data-rail-expanded', 'data-side-folded', 'data-side-foot'];
document.addEventListener('htmx:afterSwap', event => {
  if (!event.detail?.boosted) return;
  const tag = (event.detail.xhr?.responseText || '').match(/<html\b[^>]*>/i);
  if (!tag) return;
  const next = new DOMParser().parseFromString(`${tag[0]}</html>`, 'text/html').documentElement;
  for (const name of frameAttributes) {
    const value = next.getAttribute(name);
    if (value === null) document.documentElement.removeAttribute(name);
    else if (document.documentElement.getAttribute(name) !== value) document.documentElement.setAttribute(name, value);
  }
});

// Posting responses replace only the reply section. Error fragments are deliberate
// form responses, and retain the same editor fields and already uploaded files.
document.addEventListener('htmx:beforeSwap', event => {
  const d = event.detail;
  if (d?.xhr?.getResponseHeader('X-Composer-Fragment') === 'true' || d?.xhr?.getResponseHeader('X-Interaction-Page') === 'true') {
    d.shouldSwap = true; d.isError = false;
  }
});
document.addEventListener('composer:locate', event => {
  const position = event.detail?.position;
  if (Number.isSafeInteger(position) && position > 0) {
    const hash = `#floor-${position}`;
    history.replaceState(history.state, '', location.pathname + location.search + hash);
    requestAnimationFrame(() => document.getElementById(hash.slice(1))?.scrollIntoView({block:'center'}));
  }
});

// After switching views or jumping to a floor, briefly mark the target floor to help regain context. The class is
// removed by the script, so it stays visible when prefers-reduced-motion turns off the transition, just without the
// fade-out.
let floorFlashTimer = 0;
function flashTargetFloor() {
  const target = location.hash ? document.getElementById(location.hash.slice(1)) : null;
  if (!target?.id.startsWith('floor-')) return;
  clearTimeout(floorFlashTimer);
  for (const stale of document.querySelectorAll('.floor--flash')) stale.classList.remove('floor--flash');
  target.classList.add('floor--flash');
  floorFlashTimer = setTimeout(() => target.classList.remove('floor--flash'), 1600);
}
window.addEventListener('load', flashTargetFloor);
window.addEventListener('hashchange', flashTargetFloor);

// Reading-position tracking on thread pages: while scrolling, write the current floor into the address, and after
// the viewport changes reposition by floor rather than by the old scroll pixels. The address is updated with
// replaceState, without adding history entries. The floor container is looked up on every use: boosted navigation
// swaps the whole body (a thread opened from the home page has no container at DOMContentLoaded), and a reply
// replaces the floor list. Each page load and swap starts over, so no anchor or timer of the page before is used.
// The height the sticky header covers, declared in CSS as --sticky-top (docs/skins.md, "Sticky header") rather than
// measured from the header, so a layout without the top header can declare its own. The stylesheet registers it as a
// length, so it reads back resolved ("61px"); a browser without @property returns the calc() as written, and a probe
// element lets the browser resolve that.
// Also for the behavior modules (docs/skins.md, "Behavior modules").
window.gonofStickyTop = () => stickyTop();
function stickyTop() {
  const value = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--sticky-top'));
  if (Number.isFinite(value)) return value;
  const probe = document.createElement('div');
  probe.style.setProperty('position', 'absolute');
  probe.style.setProperty('visibility', 'hidden');
  probe.style.setProperty('block-size', 'var(--sticky-top)');
  document.documentElement.append(probe);
  const height = probe.getBoundingClientRect().height;
  probe.remove();
  return height || 0;
}
{
  const repliesList = () => document.getElementById('topic-replies');
  let anchor = null;
  let offset = 0;
  let scrollTimer = 0;
  let resizeTimer = 0;
  let width = innerWidth;
  let height = innerHeight;
  function locate() {
    const replies = repliesList();
    const header = stickyTop();
    const floors = replies ? [...replies.querySelectorAll('[id^="floor-"]')] : [];
    // A floor showing only its bottom edge does not count as "being read"; a threshold of about one line of text
    // avoids jitter at the boundary. In the nested view a reply's element encloses its nested replies, so of the
    // floors across that line the innermost (the last in page order) is the one being read; with none across it
    // (the line in a gap, or above the first floor) it is the next floor below.
    const line = header + 24;
    let across = null;
    let below = null;
    for (const floor of floors) {
      const box = floor.getBoundingClientRect();
      if (box.bottom <= line) continue;
      if (box.top <= line) across = floor;
      else below ??= floor;
    }
    anchor = across || below || floors[floors.length - 1] || null;
    offset = anchor ? anchor.getBoundingClientRect().top - header : 0;
  }
  function publish() {
    // The view-switch link is at the top of the page, and by the time readers scroll back up to click it the
    // visible floor has become floor 1; so the position must be recorded while scrolling, not judged at the moment
    // of the click.
    if (!anchor?.isConnected || location.hash === `#${anchor.id}`) return;
    history.replaceState(history.state, '', `${location.pathname}${location.search}#${anchor.id}`);
  }
  function restart() {
    clearTimeout(scrollTimer);
    clearTimeout(resizeTimer);
    scrollTimer = 0;
    resizeTimer = 0;
    locate();
  }
  // This file is a synchronous script in the page head and the DOM is not parsed yet at first.
  document.addEventListener('DOMContentLoaded', restart);
  document.addEventListener('htmx:afterSettle', restart);
  addEventListener('scroll', () => {
    if (resizeTimer || !repliesList()) return;
    locate();
    clearTimeout(scrollTimer);
    // Debounced to stay under Safari's rate limit on history rewrites.
    scrollTimer = setTimeout(() => { scrollTimer = 0; publish(); }, 250);
  }, { passive: true });
  addEventListener('resize', () => {
    if (innerWidth === width && innerHeight === height) return;
    width = innerWidth;
    height = innerHeight;
    if (!anchor?.isConnected) return;
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      resizeTimer = 0;
      if (!anchor?.isConnected) return;
      const top = scrollY + anchor.getBoundingClientRect().top - stickyTop() - offset;
      scrollTo({ top: Math.max(0, top), behavior: 'instant' });
    }, 120);
  });
}

// The "back to top / go to bottom" buttons at the bottom right of long pages. Pure progressive enhancement: the buttons are
// created by the script and do not appear without JS; they are not shown when the page is less than two screens
// tall, "back to top" is hidden near the top and "go to bottom" near the bottom.
// After hx-boost swaps the whole body the buttons go with it, so they are re-attached in afterSettle.
const jumpIcons = {
  top: '<svg viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M12 19V5m-6 6 6-6 6 6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>',
  bottom: '<svg viewBox="0 0 24 24" fill="none" aria-hidden="true"><path d="M12 5v14m6-6-6 6-6-6" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>',
};
let jumpFrame = 0;
function pageJump() {
  let box = document.querySelector('[data-page-jump]');
  if (box || !document.body) return box;
  box = document.createElement('div');
  box.className = 'page-jump';
  box.dataset.pageJump = '';
  for (const [direction, label] of [['top', window.gonofText('js-jump-top')], ['bottom', window.gonofText('js-jump-bottom')]]) {
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'page-jump-btn';
    button.dataset.jump = direction;
    button.setAttribute('aria-label', label);
    button.title = label;
    button.innerHTML = jumpIcons[direction];
    button.hidden = true;
    box.append(button);
  }
  document.body.append(box);
  return box;
}
function updatePageJump() {
  jumpFrame = 0;
  const box = pageJump();
  if (!box) return;
  const height = document.documentElement.scrollHeight;
  const view = innerHeight;
  const long = height > view * 2;
  box.querySelector('[data-jump="top"]').hidden = !long || scrollY < view / 2;
  box.querySelector('[data-jump="bottom"]').hidden = !long || scrollY + view > height - view / 2;
}
function schedulePageJump() {
  if (!jumpFrame) jumpFrame = requestAnimationFrame(updatePageJump);
}
// Compute once directly on load and page change: requestAnimationFrame does not run in background tabs, so it is
// only used to throttle scrolling.
document.addEventListener('DOMContentLoaded', updatePageJump);
document.addEventListener('htmx:afterSettle', updatePageJump);
addEventListener('load', updatePageJump);
addEventListener('scroll', schedulePageJump, { passive: true });
addEventListener('resize', schedulePageJump);
document.addEventListener('click', event => {
  const button = event.target instanceof Element ? event.target.closest('[data-jump]') : null;
  if (!button) return;
  const behavior = matchMedia('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth';
  if (button.dataset.jump === 'top') {
    scrollTo({ top: 0, behavior });
    // After keyboard users return to the top, Tab continues from the start of the content rather than staying on
    // the button at the very bottom of the page.
    document.getElementById('main')?.focus({ preventScroll: true });
  } else {
    scrollTo({ top: document.documentElement.scrollHeight, behavior });
  }
});

// The header "More" menu, the side column's "More" menu (frame.side_foot) and the compact header's search panel: they
// close on a click outside them or on Escape. Without JS the native details still opens and closes as usual; it just
// does not close on an outside click.
document.addEventListener('click', event => {
  for (const menu of document.querySelectorAll('.forum-more[open], .side-more[open], .masthead__find[open]')) {
    if (!menu.contains(event.target)) menu.open = false;
  }
});
document.addEventListener('keydown', event => {
  const menu = event.key === 'Escape' ? document.querySelector('.forum-more[open], .side-more[open], .masthead__find[open]') : null;
  if (menu) { menu.open = false; menu.querySelector('summary').focus(); }
});
// Opening the search panel puts the cursor in its field.
document.addEventListener('toggle', event => {
  const find = event.target;
  if (find instanceof Element && find.matches('.masthead__find') && find.open) find.querySelector('.masthead__query')?.focus();
}, true);

// On narrow screens the admin module bar (.admin-menu) and the tab bar (.section-tabs) scroll horizontally with the
// scrollbar hidden: a current item further along (such as "Tools & maintenance" or "Verification guidelines") is out of
// view as soon as the page loads, so you cannot tell where you are. After load and page change, scroll the current item
// into the center; only the scrollLeft of these two navs changes, the page itself does not scroll, and nothing moves
// when there is no overflow or the item is already visible.
// Without JS they stay at the start and can still be swiped horizontally.
function revealCurrentNav() {
  for (const bar of document.querySelectorAll('.admin-menu, .section-tabs')) {
    const current = bar.querySelector('[aria-current="page"]');
    if (!current || bar.scrollWidth <= bar.clientWidth) continue;
    const outer = bar.getBoundingClientRect(), inner = current.getBoundingClientRect();
    if (inner.left >= outer.left && inner.right <= outer.right) continue;
    bar.scrollLeft += inner.left - outer.left - (bar.clientWidth - inner.width) / 2;
  }
}
document.addEventListener('DOMContentLoaded', revealCurrentNav);
document.addEventListener('htmx:afterSettle', revealCurrentNav);

// Recently viewed: stored only in this browser's localStorage, never recorded by the server. Written when a thread
// page carries data-recent-thread, read by the data-recent-threads card in the home page sidebar. Stored under
// separate keys by the page's data-recent-owner (member uid, 0 for visitors), so after switching accounts or signing
// out nobody else's records are visible. The key also holds the forum's path prefix (<html data-base>): forums under
// different paths of one host share the storage, and a thread id of one is not a thread of another. Titles come from
// the page itself and are displayed only through textContent; addresses are rebuilt from the thread id, never
// trusting arbitrary strings in storage.
const recentLimit = 10;
const recentKey = owner => `gonof:${encodeURIComponent(document.documentElement.dataset.base || '/')}:recent-threads:${/^\d+$/.test(owner || '') ? owner : '0'}`;
function readRecent(owner) {
  let items = [];
  try { items = JSON.parse(localStorage.getItem(recentKey(owner)) || '[]'); } catch { return null; }
  if (!Array.isArray(items)) return [];
  return items.filter(item => Number.isSafeInteger(item?.id) && item.id > 0
    && typeof item.title === 'string' && Number.isFinite(item.time)).slice(0, recentLimit);
}
function writeRecent(owner, items) {
  try {
    if (items.length) localStorage.setItem(recentKey(owner), JSON.stringify(items));
    else localStorage.removeItem(recentKey(owner));
    return true;
  } catch { return false; }
}
function recordRecent() {
  const marker = document.querySelector('[data-recent-thread]');
  const id = Number(marker?.dataset.recentThread);
  if (!marker || !Number.isSafeInteger(id) || id <= 0) return;
  const owner = marker.dataset.recentOwner;
  const items = readRecent(owner);
  if (!items) return;
  const title = (marker.dataset.recentTitle || '').trim().slice(0, 200) || t('js-recent-untitled', { id: String(id) });
  writeRecent(owner, [{ id, title, url: `/thread-${id}`, time: Date.now() },
    ...items.filter(item => item.id !== id)].slice(0, recentLimit));
}
// The viewed time is written following the site's time settings, matching the server's clock::short_datetime: with
// relative times on (data-relative-hours greater than 0) and within range it reads "3 hours ago"; otherwise it is the
// date and time without the year, in the site time zone.
function recentFormat(card) {
  const integer = value => (Number.isInteger(Number(value)) && value !== '' ? Number(value) : null);
  return {
    hours: integer(card.dataset.relativeHours) ?? 0,
    // The page always writes the site time zone; should it be missing, display in the browser's time zone.
    offset: integer(card.dataset.offsetMinutes) ?? -new Date().getTimezoneOffset(),
    date: card.dataset.dateFormat || 'ymd-dash',
    clock24: card.dataset.clock24 !== 'false',
  };
}
function recentTime(time, format) {
  const elapsed = Math.floor((Date.now() - time) / 1000);
  if (format.hours > 0 && elapsed >= 0 && elapsed < format.hours * 3600) {
    if (elapsed < 60) return t('js-time-just-now');
    if (elapsed < 3600) return t('js-time-minutes-ago', { n: Math.floor(elapsed / 60) });
    if (elapsed < 86400) return t('js-time-hours-ago', { n: Math.floor(elapsed / 3600) });
    return t('js-time-days-ago', { n: Math.floor(elapsed / 86400) });
  }
  // Add the site time zone offset first, then read each field as UTC, giving the wall-clock time in the site time
  // zone.
  const at = new Date(time + format.offset * 60000);
  if (format.date === 'locale') {
    // "Follow the language" (docs/architecture.md, "Languages"): the browser's Intl in the page language, like the
    // server's ICU medium month, day and time; `at` is already shifted to the site time zone, so it is read as UTC.
    try {
      return new Intl.DateTimeFormat(document.documentElement.lang || 'en', {
        month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit',
        hourCycle: format.clock24 ? 'h23' : 'h12', timeZone: 'UTC',
      }).format(at);
    } catch { /* fall back to the fixed pattern below */ }
  }
  const pad = value => String(value).padStart(2, '0');
  const month = pad(at.getUTCMonth() + 1);
  const day = pad(at.getUTCDate());
  const date = format.date === 'ymd-cn' ? `${month}\u6708${day}\u65e5` : format.date === 'mdy-slash' ? `${month}/${day}` : `${month}-${day}`;
  const hour = at.getUTCHours();
  const minute = pad(at.getUTCMinutes());
  const clock = format.clock24 ? `${pad(hour)}:${minute}` : `${pad(hour % 12 || 12)}:${minute} ${hour < 12 ? 'AM' : 'PM'}`;
  return `${date} ${clock}`;
}
function renderRecent(card, items) {
  const list = card.querySelector('[data-recent-list]');
  const format = recentFormat(card);
  list.replaceChildren();
  for (const item of items) {
    const row = document.createElement('li');
    const link = document.createElement('a');
    // In a sub-path deployment, add the prefix given by <html data-base>.
    link.href = `${document.documentElement.dataset.base || ''}/thread-${item.id}`;
    const title = document.createElement('span');
    title.className = 'mini-list__title';
    title.textContent = item.title;
    const time = document.createElement('time');
    time.className = 'recent-time';
    time.dateTime = new Date(item.time).toISOString();
    time.textContent = recentTime(item.time, format);
    link.append(title, time);
    row.append(link);
    list.append(row);
  }
  if (!items.length) {
    const empty = document.createElement('li');
    empty.className = 'mini-list__empty';
    empty.textContent = t('js-recent-cleared');
    list.append(empty);
  }
  card.querySelector('[data-recent-clear]').hidden = !items.length;
}
// A layout may place more than one recent-local block on a page; each is filled.
function showRecent() {
  for (const card of document.querySelectorAll('[data-recent-threads]')) {
    const items = readRecent(card.dataset.recentOwner);
    // When storage cannot be read (private mode, etc.) or there are no records, the whole block stays hidden, the
    // same as without JS.
    if (!items?.length) { card.hidden = true; continue; }
    renderRecent(card, items);
    card.hidden = false;
  }
}
function syncRecent() { recordRecent(); showRecent(); }
document.addEventListener('DOMContentLoaded', syncRecent);
document.addEventListener('htmx:afterSettle', event => { if (event.detail?.target === document.body) syncRecent(); });
document.addEventListener('click', event => {
  const button = event.target instanceof Element ? event.target.closest('[data-recent-clear]') : null;
  const card = button?.closest('[data-recent-threads]');
  if (!card) return;
  writeRecent(card.dataset.recentOwner, []);
  // Every block of the page shows the same records.
  for (const other of document.querySelectorAll('[data-recent-threads]')) {
    if (!other.hidden) renderRecent(other, []);
  }
  card.querySelector('.panel__title')?.focus();
});

// Unread threads (docs/skins.md, "Unread"): which threads have posts the reader has not seen is kept only in this
// browser's localStorage and never sent to the server. The key is gonof:<path prefix>:read:<uid>, the uid from
// <meta name="gonof-reader"> (0 for visitors), so the accounts of one device keep their own and signing out clears
// nothing. The value is {"since": ms, "threads": {"<tid>": [floor, ms]}}: the starting point, before which everything
// counts as read (taken the first time, and again after the progress is cleared), and for each thread opened since,
// the highest floor read and when, for at most readLimit threads (the least recently read are dropped).
// A thread page records its page data block's thread.read_through, the floor the page counts as read up to (and the
// replies section's data-read-through after a posted reply swaps it). Topic rows and the board directory's boards
// compare their highest floor with that, or without a record their last activity with the starting point, and get
// is-unread, data-unread="N" (N new floors, when known) and a span.row-unread with the words for screen readers. A topic
// row the reader opened and has read to its last floor gets is-read instead, as Discourse marks the topics visited.
const readLimit = 1000;
const reader = () => {
  const uid = document.querySelector('meta[name="gonof-reader"]')?.content || '';
  return /^\d+$/.test(uid) ? uid : '0';
};
const readKey = uid => `gonof:${encodeURIComponent(document.documentElement.dataset.base || '/')}:read:${uid}`;
const floorOf = value => {
  const number = Number(value);
  return Number.isSafeInteger(number) && number > 0 ? number : 0;
};
function pageData() {
  try { return JSON.parse(document.getElementById('gonof-page')?.textContent || 'null'); } catch { return null; }
}
// The server's time now, from the page data block's `now` and how far this device's clock moved since the block came
// (the device's own reading alone when the block has none). Pages compare their times with the starting point, which
// is the server's, so a device clock that is fast does not push the starting point past posts still to come, nor one
// that is slow pull it back before posts already shown. The difference is measured once per block, when syncUnread
// first sees it (the replies section a posted reply swaps in leaves the block as it was), so a starting point written
// later, after the progress was cleared in another tab, is still the server's present. It is taken down to the whole
// second, as pages write every time it is compared with: milliseconds would change no comparison and only order two
// starting points of the same second by chance.
let serverClock = { now: null, offset: 0 };
function serverNow(data) {
  const now = typeof data?.now === 'string' ? data.now : null;
  if (now !== serverClock.now) {
    const at = Date.parse(now || '');
    serverClock = { now, offset: Number.isFinite(at) ? at - Date.now() : 0 };
  }
  return Math.floor((Date.now() + serverClock.offset) / 1000) * 1000;
}
// The latest time the page shows: a new starting point is never earlier, so a first visit marks nothing unread.
function latestShown(data) {
  const times = [
    ...[...document.querySelectorAll('.rows--topics time.row-meta__time')].map(time => time.getAttribute('datetime')),
    ...(Array.isArray(data?.thread?.floors) ? data.thread.floors.map(floor => floor?.at) : []),
    ...(Array.isArray(data?.directory) ? data.directory.map(board => board?.last_post?.at) : []),
  ].map(text => Date.parse(text || '')).filter(Number.isFinite);
  return Math.max(serverNow(data), ...times);
}
function writeRead(uid, state) {
  try { localStorage.setItem(readKey(uid), JSON.stringify(state)); return true; } catch { return false; }
}
// The reader's state, or null when storage cannot be used. A missing or unreadable value starts over at the page's
// starting point, which is written at once.
function readRead(uid, data) {
  let value = null;
  try { value = localStorage.getItem(readKey(uid)); } catch { return null; }
  try { value = JSON.parse(value || 'null'); } catch { value = null; }
  const since = Number(value?.since);
  if (!Number.isFinite(since) || since <= 0) {
    const state = { since: latestShown(data), threads: {} };
    return writeRead(uid, state) ? state : null;
  }
  const threads = {};
  const stored = value.threads && typeof value.threads === 'object' ? value.threads : {};
  for (const [tid, entry] of Object.entries(stored)) {
    if (floorOf(tid) && Array.isArray(entry) && floorOf(entry[0]) && Number.isFinite(entry[1])) threads[tid] = [entry[0], entry[1]];
  }
  return { since, threads };
}
function recordRead(data) {
  const tid = data?.type === 'thread' ? floorOf(data.tid) : 0;
  if (!tid) return;
  const through = Math.max(floorOf(data.thread?.read_through),
    floorOf(document.getElementById('topic-replies')?.dataset.readThrough));
  if (!through) return;
  const uid = reader();
  const state = readRead(uid, data);
  if (!state) return;
  state.threads[tid] = [Math.max(state.threads[tid]?.[0] || 0, through), Date.now()];
  const ids = Object.keys(state.threads);
  if (ids.length > readLimit) {
    ids.sort((a, b) => state.threads[a][1] - state.threads[b][1]);
    for (const id of ids.slice(0, ids.length - readLimit)) delete state.threads[id];
  }
  writeRead(uid, state);
}
// null when read, 0 when unread without a count (not opened since the starting point), else the number of new floors.
// Pages write times to the second, so activity within the second the starting point was taken counts as before it.
function unreadCount(state, tid, highest, at) {
  const entry = state.threads[tid];
  if (entry) return highest > entry[0] ? highest - entry[0] : null;
  return at > state.since ? 0 : null;
}
function markUnread(item, title, count, opened = false) {
  const unread = count !== null;
  item.classList.toggle('is-unread', unread);
  item.classList.toggle('is-read', opened && !unread);
  if (unread && count > 0) item.dataset.unread = String(count);
  else delete item.dataset.unread;
  let words = title.parentElement.querySelector(':scope > .row-unread');
  if (!unread) { words?.remove(); return; }
  if (!words) {
    words = document.createElement('span');
    words.className = 'row-unread';
    title.after(words);
  }
  words.textContent = count > 0 ? t('js-unread-replies', { count }) : t('js-unread');
}
function showUnread(data) {
  const rows = [...document.querySelectorAll('.rows--topics > [data-thread-id][data-maxposition]')];
  const boards = Array.isArray(data?.directory) ? data.directory : [];
  const directory = document.querySelector('[data-board-directory]');
  // A topic list counts even when it is empty (a search without results, a new board): it still writes the starting
  // point, or the first thread to appear in it would come before a starting point taken later.
  if (!document.querySelector('.rows--topics') && !(directory && boards.length)) return;
  const state = readRead(reader(), data);
  if (!state) return;
  for (const row of rows) {
    const title = row.querySelector('.row-title');
    const tid = floorOf(row.dataset.threadId);
    if (!title || !tid) continue;
    const at = Date.parse(row.querySelector('time.row-meta__time')?.getAttribute('datetime') || '');
    markUnread(row, title, unreadCount(state, tid, floorOf(row.dataset.maxposition), at), !!state.threads[tid]);
  }
  for (const board of boards) {
    const fid = floorOf(board?.fid);
    const item = fid ? directory?.querySelector(`.board-dir__item[data-board="${fid}"]`) : null;
    const title = item?.querySelector('.board-dir__last-title');
    if (!title) continue;
    const post = board.last_post;
    const tid = floorOf(post?.tid);
    markUnread(item, title, tid ? unreadCount(state, tid, floorOf(post.max_position), Date.parse(post.at || '')) : null);
  }
}
function syncUnread() {
  const data = pageData();
  serverNow(data);
  recordRead(data);
  showUnread(data);
}
document.addEventListener('DOMContentLoaded', syncUnread);
// Boosted navigation (a new page and page data block), paging, and the replies section a posted reply swaps in.
document.addEventListener('htmx:afterSettle', syncUnread);
// Another tab of this site read a thread or cleared the progress.
addEventListener('storage', event => {
  if (event.key === null || event.key === readKey(reader())) showUnread(pageData());
});
// "Clear reading progress on this device" in the reading preferences: forgets this account's state here; the next
// list or thread page starts over from that moment.
document.addEventListener('click', event => {
  const button = event.target instanceof Element ? event.target.closest('[data-read-clear]') : null;
  if (!button) return;
  try { localStorage.removeItem(readKey(reader())); } catch { return; }
  const status = button.parentElement?.querySelector('[data-read-status]');
  if (status) status.textContent = t('js-read-cleared');
});

// Emoji zoom on hover: a per-device switch (localStorage, off by default), not stored in the database and not tied
// to the account.
// When on, emoji characters in post bodies are wrapped in span.emoji--large, leaving code and already wrapped ones
// alone; with reduced motion the CSS does not zoom. The switch appears only on the reading preferences page, and the
// whole block is hidden when storage is unavailable (private mode throws) or without JS.
const emojiZoomKey = 'gonof-emoji-zoom';
const emojiPattern = /\p{Regional_Indicator}{2}|\p{Extended_Pictographic}(?:️|\p{Emoji_Modifier})?(?:‍\p{Extended_Pictographic}(?:️|\p{Emoji_Modifier})?)*/gu;
function emojiZoomEnabled() {
  try { return localStorage.getItem(emojiZoomKey) === '1'; } catch { return false; }
}
function wrapEmoji() {
  if (!emojiZoomEnabled()) return;
  for (const content of document.querySelectorAll('.prose')) {
    const walker = document.createTreeWalker(content, NodeFilter.SHOW_TEXT, {
      acceptNode: node => node.parentElement?.closest('code, pre, script, style, .emoji--large')
        ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT,
    });
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    for (const node of nodes) {
      const text = node.nodeValue || '';
      const matches = [...text.matchAll(emojiPattern)];
      if (!matches.length) continue;
      const fragment = document.createDocumentFragment();
      let last = 0;
      for (const match of matches) {
        if (match.index > last) fragment.append(text.slice(last, match.index));
        const span = document.createElement('span');
        span.className = 'emoji--large';
        span.textContent = match[0];
        fragment.append(span);
        last = match.index + match[0].length;
      }
      if (last < text.length) fragment.append(text.slice(last));
      node.replaceWith(fragment);
    }
  }
}
function showEmojiZoomSetting() {
  const panel = document.querySelector('[data-device-settings]');
  const toggle = panel?.querySelector('[data-emoji-zoom-toggle]');
  if (!toggle) return;
  try { localStorage.getItem(emojiZoomKey); } catch { return; }
  toggle.checked = emojiZoomEnabled();
  panel.hidden = false;
}
function syncEmojiZoom() { wrapEmoji(); showEmojiZoomSetting(); }
document.addEventListener('DOMContentLoaded', syncEmojiZoom);
document.addEventListener('htmx:afterSettle', syncEmojiZoom);
document.addEventListener('change', event => {
  const toggle = event.target instanceof Element ? event.target.closest('[data-emoji-zoom-toggle]') : null;
  if (!toggle) return;
  try {
    if (toggle.checked) localStorage.setItem(emojiZoomKey, '1');
    else localStorage.removeItem(emojiZoomKey);
  } catch { toggle.checked = false; }
});
// YouTube placeholder: the server outputs only a local placeholder and an external link, and the youtube-nocookie.com
// player is inserted only after "Load player" is clicked. The video ID is already validated by the server and is
// validated once more here; no innerHTML.
// The site's Referrer-Policy is same-origin and YouTube rejects embeds without a referrer with error 153, so the
// iframe sets strict-origin-when-cross-origin on its own, sending only this site's domain.
function showMediaButtons() {
  for (const button of document.querySelectorAll('[data-media-load]')) button.hidden = false;
}
document.addEventListener('DOMContentLoaded', showMediaButtons);
document.addEventListener('htmx:afterSettle', showMediaButtons);
document.addEventListener('click', event => {
  const button = event.target instanceof Element ? event.target.closest('[data-media-load]') : null;
  const figure = button?.closest('.video-embed');
  if (!figure) return;
  const id = figure.dataset.youtube || '';
  if (!/^[A-Za-z0-9_-]{11}$/.test(id)) return;
  const start = /^[1-9][0-9]{0,5}$/.test(figure.dataset.start || '') ? `&start=${figure.dataset.start}` : '';
  const frame = document.createElement('iframe');
  frame.className = 'video-embed__frame';
  frame.title = figure.querySelector('.video-embed__title')?.textContent || t('js-video-title');
  frame.allow = 'accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; fullscreen';
  frame.allowFullscreen = true;
  frame.referrerPolicy = 'strict-origin-when-cross-origin';
  frame.src = `https://www.youtube-nocookie.com/embed/${id}?autoplay=1${start}`;
  figure.querySelector('.video-embed__notice')?.remove();
  button.remove();
  figure.insertBefore(frame, figure.querySelector('.video-embed__actions'));
  frame.focus();
});
// The update page while a one-click upgrade runs ([data-upgrade-wait], templates/manage/updates.html) reloads every
// 3 seconds, but only once the forum answers. Between the old process exiting and systemd starting the new version
// the forum is gone for several seconds; a plain refresh in that gap lands on the reverse proxy's 502 page (or the
// browser's connection error), which never refreshes again. Without JavaScript a <noscript> meta refresh does the
// plain version.
let upgradeWait = 0;
function waitForUpgrade() {
  if (upgradeWait || !document.querySelector('[data-upgrade-wait]')) return;
  const address = location.pathname + location.search;
  const poll = async () => {
    try {
      const response = await fetch(address, { cache: 'no-store', credentials: 'same-origin', signal: AbortSignal.timeout?.(10000) });
      if (response.ok) {
        location.replace(address);
        return;
      }
    } catch {}
    upgradeWait = setTimeout(poll, 3000);
  };
  upgradeWait = setTimeout(poll, 3000);
}
document.addEventListener('DOMContentLoaded', waitForUpgrade);

// Text areas whose limit is in UTF-8 bytes (`data-max-bytes`: the policy, navigation and mail template pages).
// `maxlength` counts characters, so a body of Chinese text could pass it at three times the bytes the server takes;
// the byte count is checked here and the form will not submit while it is over. Without JavaScript the server
// refuses it with the same limit.
document.addEventListener('input', event => {
  const field = event.target;
  if (!(field instanceof HTMLTextAreaElement) || !field.dataset.maxBytes) return;
  const max = Number(field.dataset.maxBytes);
  const size = new TextEncoder().encode(field.value).length;
  field.setCustomValidity(size > max ? window.gonofText('js-text-too-long', { size: String(size), max: String(max) }) : '');
});

// Behavior modules (docs/skins.md, "Behavior modules"). Each module script registers itself once with
// gonofModule(name, { start, after }) and gets back { enabled, options }. start(scope, { reason, options }) runs
// while the page loads the module (<html data-behaviors>): with the document once the page is ready (or at once for
// a module loaded later), and after every gonof:swap (every HTMX swap, and those page scripts dispatch) with each
// element the swap brought into the page, swaps settled together handled at once and parts inside another left out. Modules run in the order they registered, except that
// each comes after the modules its `after` lists. An error in one is logged and does not stop the others. options are
// the skin's [behaviors.options.<name>] from <meta name="gonof-behavior-options">.
const modules = [];
let modulesReady = false;
let swappedScopes = null;
const moduleEnabled = name => (document.documentElement.dataset.behaviors || '').split(' ').includes(name);
function moduleOptions(name) {
  try { return JSON.parse(document.querySelector('meta[name="gonof-behavior-options"]')?.content || '{}')[name] || {}; } catch { return {}; }
}
function modulesInOrder() {
  const placed = new Set();
  const order = [];
  const visit = (module, path) => {
    if (placed.has(module.name) || path.has(module.name)) return;
    path.add(module.name);
    for (const name of module.after) {
      const before = modules.find(other => other.name === name);
      if (before) visit(before, path);
    }
    placed.add(module.name);
    order.push(module);
  };
  for (const module of modules) visit(module, new Set());
  return order;
}
function startModule(module, scope, reason) {
  if (!moduleEnabled(module.name)) return;
  try { module.start(scope, { reason, options: moduleOptions(module.name) }); } catch (error) { console.error(error); }
}
window.gonofModule = (name, { start = () => {}, after = [] } = {}) => {
  if (modules.some(module => module.name === name)) return null;
  const module = { name, start, after };
  modules.push(module);
  // A module that arrives after the page is ready (a boosted navigation brought it) starts once its script has run to
  // the end, so its own declarations exist.
  if (modulesReady) queueMicrotask(() => startModule(module, document, 'ready'));
  return { enabled: () => moduleEnabled(name), options: () => moduleOptions(name) };
};
// The element a swap brought into the page: htmx fires afterSettle on each one, the new elements of an outerHTML swap
// and each part swapped out of band included, while detail.target names the element swapped (for an outerHTML swap
// the one replaced, no longer in the page). The document for a boosted navigation, which swaps the body; null when
// what was swapped is no longer in the page.
function swapScope(event) {
  const isPage = element => element === document.body || element === document.documentElement;
  for (const element of [event.target, event.detail?.target]) {
    if (element instanceof Element && element.isConnected) return isPage(element) ? document : element;
  }
  return null;
}
function startSwapped() {
  const scopes = [...swappedScopes];
  swappedScopes = null;
  const outer = scopes.includes(document) ? [document] : scopes.filter(scope => scope.isConnected && !scopes.some(other => other !== scope && other.contains(scope)));
  for (const module of modulesInOrder()) for (const scope of outer) startModule(module, scope, 'swap');
}

// Fixed events for page scripts and skins (docs/skins.md, "Script events"), both dispatched on document and
// registered last, so they come after this file's own handlers: gonof:ready once the page has loaded, gonof:swap
// after every HTMX swap has settled, with the swapped element as detail.target (document.body after a boosted
// navigation) and the element it brought into the page as detail.scope (the document after a boosted navigation).
// The behavior modules start just before gonof:ready, and once every part of a swap has settled (a microtask after its
// gonof:swap events, below).
document.addEventListener('DOMContentLoaded', () => {
  modulesReady = true;
  for (const module of modulesInOrder()) startModule(module, document, 'ready');
  document.dispatchEvent(new CustomEvent('gonof:ready'));
});
document.addEventListener('htmx:afterSettle', event => {
  document.dispatchEvent(new CustomEvent('gonof:swap', { detail: { target: event.detail?.target ?? null, scope: swapScope(event) } }));
});
// The modules start again after every gonof:swap: those above, and those a page script dispatches after adding markup
// itself, with what it added as detail.target (or detail.scope); one without either means the whole document.
document.addEventListener('gonof:swap', event => {
  const detail = event.detail || {};
  let scope = document;
  if ('scope' in detail) scope = detail.scope;
  else if (detail.target instanceof Element) scope = detail.target.isConnected ? (detail.target === document.body ? document : detail.target) : null;
  if (!scope) return;
  if (!swappedScopes) {
    swappedScopes = new Set();
    queueMicrotask(startSwapped);
  }
  swappedScopes.add(scope);
});
})();
