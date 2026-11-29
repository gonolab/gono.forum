// The likers behavior module (docs/skins.md, "Behavior modules"): for signed-in members, on thread pages, a line over
// the actions of each post with likes that names up to three of the latest likers and counts the rest ("Ann, Bo and 4
// others liked this"). It asks `/api/likers` about the page's posts with likes (their ids from the like controls,
// `#reaction-<pid>`), which names only members whose space this member may see and whom they have not blocked; the
// line is p.floor__likers before the floor's own .actions-bar. After a like or an unlike the post is asked about
// again. Floors added later (a reply posted in place, the next page of infinite-scroll) are asked about too. Visitors
// see the counts alone, as without the module.
(() => {
  if (window.gonofBehaviorLikers) return;
  window.gonofBehaviorLikers = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('likers');
  const member = () => (document.querySelector('meta[name="gonof-reader"]')?.content || '0') !== '0';
  const base = () => root.dataset.base || '';
  const FLOORS = 'article.thread .floor, #topic-replies .floor';
  const MAX = 50;
  // Answers of this page by post id, and the ids a request is out for.
  let known = new Map();
  const pending = new Set();

  function control(floor) {
    return floor.querySelector(':scope > .row-body > .actions-bar form.reaction-control[id^="reaction-"]');
  }
  function pid(form) {
    return Number(form?.id.slice('reaction-'.length)) || 0;
  }
  function count(form) {
    return Number(form?.querySelector('[data-reaction-count]')?.textContent.replace(/\D/g, '') || 0);
  }
  function line(floor, answer) {
    const bar = floor.querySelector(':scope > .row-body > .actions-bar');
    let p = floor.querySelector(':scope > .row-body > .floor__likers');
    if (!answer || !answer.total) {
      p?.remove();
      return;
    }
    if (!p) {
      p = document.createElement('p');
      p.className = 'floor__likers';
      bar.before(p);
    }
    p.replaceChildren();
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('class', 'floor__likers-icon');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.8');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('focusable', 'false');
    const rect = document.createElementNS('http://www.w3.org/2000/svg', 'rect');
    for (const [name, value] of [['x', '3.5'], ['y', '10'], ['width', '3.5'], ['height', '9.5'], ['rx', '1']]) rect.setAttribute(name, value);
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', 'M7 10.5 10.6 4c1.3 0 2.2 1 2.2 2.2V9.5h5a2 2 0 0 1 2 2.3l-1.1 5.9a2 2 0 0 1-2 1.8H7');
    svg.append(rect, path);
    p.append(svg);
    const names = answer.names || [];
    if (!names.length) {
      p.append(t('js-likers-count', { total: answer.total }));
      return;
    }
    // The names as the page's language joins a list, the likes beyond them as its last item; the sentence around them
    // comes from js-likers, split where $names goes.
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
  }
  function mark() {
    for (const floor of document.querySelectorAll(FLOORS)) {
      const id = pid(control(floor));
      if (id && known.has(id)) line(floor, known.get(id));
    }
  }
  async function ask() {
    if (!enabled() || !member()) return;
    const asked = [...new Set([...document.querySelectorAll(FLOORS)]
      .map(control)
      .filter(form => form && count(form) > 0)
      .map(pid))]
      .filter(id => id > 0 && !known.has(id) && !pending.has(id))
      .slice(0, MAX);
    if (!asked.length) { mark(); return; }
    for (const id of asked) pending.add(id);
    try {
      const response = await fetch(`${base()}/api/likers?pids=${asked.join(',')}`, { credentials: 'same-origin' });
      if (!response.ok) throw new Error(String(response.status));
      const answer = (await response.json()).likers || {};
      for (const id of asked) known.set(id, answer[String(id)] || null);
      mark();
    } catch {
      // Left without names; the counts stay.
    } finally {
      for (const id of asked) pending.delete(id);
    }
  }

  document.addEventListener('gonof:ready', () => { known = new Map(); ask(); });
  document.addEventListener('gonof:swap', event => {
    if (event.detail?.target === document.body) known = new Map();
    ask();
  });
  // A like or an unlike swapped the post's like control: ask about that post again.
  document.addEventListener('htmx:afterSwap', event => {
    const form = event.detail?.elt?.closest?.('form.reaction-control') || event.target?.closest?.('form.reaction-control');
    const id = pid(document.getElementById(form?.id || '') || form);
    if (!id) return;
    known.delete(id);
    const floor = document.getElementById(`reaction-${id}`)?.closest('.floor');
    if (floor && count(control(floor)) === 0) line(floor, null);
    ask();
  });
  if (document.readyState !== 'loading') ask();
})();
