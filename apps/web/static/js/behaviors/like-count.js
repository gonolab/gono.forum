// The like-count behavior module (docs/skins.md, "Behavior modules"): for signed-in members, on thread pages, the
// likes of a post become a button of their own before its like control (button.like-count, aria-expanded), as
// Discourse has them: the control keeps the icon and its own count is hidden, and pressing the count shows who liked
// the post in a line over the actions (p.floor__likers, the likers module's line: up to three of the latest likers
// named and the rest counted), pressing it again hides it. The names come from `/api/likers` when the line first
// opens, which names only members whose space this member may see and whom they have not blocked. After a like or an
// unlike the post's button is drawn again, and an open line asks again. Posts without likes have no button. Visitors
// keep the counts in the like controls, as without the module.
(() => {
  if (window.gonofBehaviorLikeCount) return;
  window.gonofBehaviorLikeCount = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('like-count');
  const member = () => (document.querySelector('meta[name="gonof-reader"]')?.content || '0') !== '0';
  const base = () => root.dataset.base || '';
  const FLOORS = 'article.thread .floor, #topic-replies .floor';
  // Answers by post id, kept while the page lasts.
  let known = new Map();

  // The like control of a floor: a form, or a disabled button on the member's own post.
  function control(floor) {
    return floor.querySelector(':scope > .row-body > .actions-bar > [id^="reaction-"]');
  }
  function pid(element) {
    return Number(element?.id.slice('reaction-'.length)) || 0;
  }
  function count(element) {
    return Number(element?.querySelector('[data-reaction-count]')?.textContent.replace(/\D/g, '') || 0);
  }
  function line(floor, id, answer) {
    const bar = floor.querySelector(':scope > .row-body > .actions-bar');
    let p = floor.querySelector(':scope > .row-body > .floor__likers');
    if (!p) {
      p = document.createElement('p');
      p.className = 'floor__likers';
      p.id = `likers-${id}`;
      p.hidden = true;
      bar.before(p);
    }
    p.replaceChildren();
    const icon = control(floor)?.querySelector('svg.actions-bar__icon')?.cloneNode(true);
    if (icon) {
      icon.setAttribute('class', 'floor__likers-icon');
      p.append(icon);
    }
    if (!answer) {
      p.append(t('js-likers-count', { total: count(control(floor)) }));
      return p;
    }
    const names = answer.names || [];
    if (!names.length) {
      p.append(t('js-likers-count', { total: answer.total }));
      return p;
    }
    // As the likers module writes it: the names as the page's language joins a list, the rest as its last item.
    const others = Math.max(0, answer.total - names.length);
    const items = names.map(name => name.name);
    if (others) items.push(t('js-likers-others', { others }));
    let parts;
    try {
      parts = new Intl.ListFormat(root.lang || 'en', { type: 'conjunction' }).formatToParts(items);
    } catch {
      parts = items.flatMap((value, index) => (index ? [{ type: 'literal', value: ', ' }] : []).concat({ type: 'element', value }));
    }
    const MARK = '\u0001';
    const [before, after = ''] = t('js-likers', { names: MARK }).split(MARK);
    p.append(before);
    let index = 0;
    for (const part of parts) {
      if (part.type !== 'element') { p.append(part.value); continue; }
      const name = names[index++];
      if (!name) { p.append(part.value); continue; }
      const link = document.createElement('a');
      link.href = name.href;
      link.textContent = name.name;
      link.setAttribute('translate', 'no');
      p.append(link);
    }
    p.append(after);
    return p;
  }
  async function answer(id) {
    if (known.has(id)) return known.get(id);
    try {
      const response = await fetch(`${base()}/api/likers?pids=${id}`, { credentials: 'same-origin' });
      if (!response.ok) throw new Error(String(response.status));
      const found = (await response.json()).likers?.[String(id)] || null;
      known.set(id, found);
      return found;
    } catch {
      return null;
    }
  }
  async function show(floor, button, open) {
    const id = pid(control(floor));
    if (!id) return;
    button.setAttribute('aria-expanded', String(open));
    if (!open) {
      const p = floor.querySelector(':scope > .row-body > .floor__likers');
      if (p) p.hidden = true;
      return;
    }
    button.setAttribute('aria-busy', 'true');
    const found = await answer(id);
    button.removeAttribute('aria-busy');
    // Closed again, or drawn anew, while the answer was on its way.
    if (button.getAttribute('aria-expanded') !== 'true' || !button.isConnected) return;
    line(floor, id, found).hidden = false;
  }
  function draw(floor) {
    const like = control(floor);
    const id = pid(like);
    const old = floor.querySelector(':scope > .row-body > .actions-bar > .like-count');
    const wasOpen = old?.getAttribute('aria-expanded') === 'true';
    old?.remove();
    const total = count(like);
    if (!id || !total) {
      floor.querySelector(':scope > .row-body > .floor__likers')?.remove();
      return;
    }
    const own = like.querySelector('[data-reaction-count]');
    if (own) own.hidden = true;
    const button = document.createElement('button');
    button.type = 'button';
    button.className = 'like-count';
    button.dataset.enhanced = 'like-count';
    button.setAttribute('aria-expanded', 'false');
    button.setAttribute('aria-controls', `likers-${id}`);
    button.setAttribute('aria-label', t('js-like-count', { count: total }));
    button.textContent = String(total);
    button.addEventListener('click', () => show(floor, button, button.getAttribute('aria-expanded') !== 'true'));
    like.before(button);
    // The line belongs to the button's post: one left from before is hidden, or asked about again if it was open.
    const p = floor.querySelector(':scope > .row-body > .floor__likers');
    if (p) p.hidden = true;
    if (wasOpen) show(floor, button, true);
  }
  function start() {
    if (!enabled() || !member()) return;
    for (const floor of document.querySelectorAll(FLOORS)) {
      if (!floor.querySelector(':scope > .row-body > .actions-bar > .like-count')) draw(floor);
    }
  }

  document.addEventListener('gonof:ready', () => { known = new Map(); start(); });
  document.addEventListener('gonof:swap', event => {
    if (event.detail?.target === document.body) known = new Map();
    start();
  });
  // A like or an unlike swapped the post's like control: its count changed, so draw its button again.
  document.addEventListener('htmx:afterSwap', event => {
    if (!enabled() || !member()) return;
    const swapped = event.detail?.elt?.closest?.('[id^="reaction-"]') || event.target?.closest?.('[id^="reaction-"]');
    const id = pid(swapped);
    if (!id) return;
    known.delete(id);
    const floor = document.getElementById(`reaction-${id}`)?.closest('.floor');
    if (floor) draw(floor);
  });
  if (document.readyState !== 'loading') start();
})();
