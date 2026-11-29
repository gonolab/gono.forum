// The user-card behavior module (docs/skins.md, "Behavior modules"): on thread pages, pressing a member's name in a
// floor's head, the avatar beside it, a name in the thread summary's people or in a likers line opens a card over the
// page (div.user-card, a non-modal role="dialog" named by the member's name) instead of leaving it, as Discourse's
// user card does. The card holds the member's head from their space (the [data-profile-head] section of
// /space/<uid>, fetched as an HTMX request and added with htmx.swap, so its buttons work as there: message, follow,
// block, report) and a link to the space (a.user-card__space). Escape, a click outside or following a link closes it,
// and Escape gives the focus back to the name. A press with a modifier key or another button, or a member whose space
// the visitor may not see, goes to the space as before. Without JavaScript the names are links to the spaces.
(() => {
  if (window.gonofBehaviorUserCard) return;
  window.gonofBehaviorUserCard = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('user-card');
  const base = () => root.dataset.base || '';
  const NAMES = '.floor__byline a.row-author, .thread-summary__people a, .floor__likers a';
  let card = null;
  let trigger = null;
  let asked = 0;

  // The member's id from a link to their space, /space/<uid> under the site's base.
  function uid(link) {
    if (!(link instanceof HTMLAnchorElement)) return 0;
    const url = new URL(link.href, location.href);
    if (url.origin !== location.origin) return 0;
    const match = url.pathname.slice(base().length).match(/^\/space\/(\d+)$/);
    return match ? Number(match[1]) : 0;
  }
  // The link a press on the page stands for: a name, or the avatar of a floor, which stands for its author's name.
  function linkOf(target) {
    const name = target.closest(NAMES);
    if (name) return name;
    const avatar = target.closest('.floor > .row-avatar');
    return avatar ? avatar.parentElement.querySelector(':scope > .row-body > .floor__head a.row-author') : null;
  }
  function close(focus) {
    if (!card) return;
    card.remove();
    card = null;
    asked += 1;
    if (focus && trigger?.isConnected) trigger.focus();
    trigger = null;
  }
  function place(box, from) {
    const rect = from.getBoundingClientRect();
    const width = box.offsetWidth;
    const left = Math.min(Math.max(8, rect.left), Math.max(8, innerWidth - width - 8));
    box.style.left = `${left + scrollX}px`;
    box.style.top = `${rect.bottom + scrollY + 8}px`;
  }
  async function open(link, id) {
    close(false);
    trigger = link;
    const ticket = ++asked;
    const href = link.href;
    let html = '';
    try {
      const response = await fetch(href, { credentials: 'same-origin', headers: { 'HX-Request': 'true' } });
      if (!response.ok || !(response.headers.get('content-type') || '').includes('text/html')) throw new Error('not a page');
      html = await response.text();
      if (!new DOMParser().parseFromString(html, 'text/html').querySelector('[data-profile-head]')) throw new Error('no head');
    } catch {
      if (ticket === asked) window.location.href = href;
      return;
    }
    // Another card was asked for, or this one closed, while the answer was on its way.
    if (ticket !== asked) return;
    const box = document.createElement('div');
    box.className = 'user-card';
    box.id = 'user-card';
    box.dataset.enhanced = 'user-card';
    box.setAttribute('role', 'dialog');
    box.setAttribute('tabindex', '-1');
    const body = document.createElement('div');
    body.className = 'user-card__body';
    const foot = document.createElement('p');
    foot.className = 'user-card__foot';
    const space = document.createElement('a');
    space.className = 'user-card__space';
    space.setAttribute('href', link.getAttribute('href'));
    space.textContent = t('js-user-card-space');
    foot.append(space);
    box.append(body, foot);
    document.body.append(box);
    card = box;
    htmx.swap(body, html, { swapStyle: 'innerHTML', swapDelay: 0, settleDelay: 0, ignoreTitle: true }, { select: '[data-profile-head]' });
    // The head's heading is the space page's; in the card the name only names the dialog.
    const heading = body.querySelector('h1.person__name');
    if (heading) {
      const name = document.createElement('p');
      name.className = heading.className;
      name.setAttribute('translate', 'no');
      name.append(...heading.childNodes);
      heading.replaceWith(name);
    }
    const name = body.querySelector('.person__name');
    if (name) {
      name.id = 'user-card-name';
      box.setAttribute('aria-labelledby', name.id);
    } else {
      box.setAttribute('aria-label', link.textContent.trim());
    }
    box.dataset.uid = String(id);
    place(box, link);
    box.focus({ preventScroll: true });
  }

  // Before htmx's own handler of the boosted links, in the capture phase: a name opens its card and goes no further.
  document.addEventListener('click', event => {
    if (!enabled() || event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    const target = event.target instanceof Element ? event.target : null;
    if (!target || card?.contains(target) || !document.querySelector('article.thread')) return;
    const link = linkOf(target);
    const id = uid(link);
    if (!id) return;
    event.preventDefault();
    event.stopPropagation();
    if (card && trigger === link) close(true);
    else open(link, id);
  }, true);
  // A click outside the card closes it; a link in it leads away and closes it on its way.
  document.addEventListener('click', event => {
    if (!card) return;
    const target = event.target instanceof Element ? event.target : null;
    if (!target) return;
    if (!card.contains(target) || target.closest('a[href]')) close(false);
  });
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && card) {
      event.preventDefault();
      close(true);
    }
  });
  // The card goes with the page it opened on.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) close(false); });
  addEventListener('resize', () => close(false));
})();
