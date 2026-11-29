// The repliers behavior module (docs/skins.md, "Behavior modules"): on thread pages, a line over the actions of each
// post others replied to that names up to three of the latest repliers, each linking to their reply, and counts the
// rest ("Ann, Bo, and 4 others replied to this"). It asks `/api/repliers` about the page's posts (their ids from the
// like controls, `#reaction-<pid>`), which answers for the posts this visitor may read and leaves out members a
// signed-in member has blocked; the line is p.floor__repliers before the floor's likers line (the likers module) or
// its own .actions-bar. When floors are added (a reply posted in place, the next page of infinite-scroll, replies
// opened in place) the page's posts are asked about again, since a new reply may answer one already shown.
(() => {
  if (window.gonofBehaviorRepliers) return;
  window.gonofBehaviorRepliers = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('repliers');
  const base = () => root.dataset.base || '';
  const FLOORS = 'article.thread .floor, #topic-replies .floor, .floor__inline-replies .floor';
  const MAX = 50;
  let asking = false;
  let again = false;

  function pid(floor) {
    const form = floor.querySelector(':scope > .row-body > .actions-bar form.reaction-control[id^="reaction-"]');
    return Number(form?.id.slice('reaction-'.length)) || 0;
  }
  function icon() {
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('class', 'floor__repliers-icon');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.8');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('focusable', 'false');
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', 'M9 14 4 9l5-5M4 9h10.5a5.5 5.5 0 0 1 0 11H11');
    svg.append(path);
    return svg;
  }
  function line(floor, answer) {
    let p = floor.querySelector(':scope > .row-body > .floor__repliers');
    const names = answer?.names || [];
    if (!answer || !answer.total || !names.length) {
      p?.remove();
      return;
    }
    if (!p) {
      p = document.createElement('p');
      p.className = 'floor__repliers';
      const before = floor.querySelector(':scope > .row-body > .floor__likers')
        || floor.querySelector(':scope > .row-body > .actions-bar');
      if (!before) return;
      before.before(p);
    }
    p.replaceChildren(icon());
    // The names as the page's language joins a list, the members beyond them as its last item; the sentence around
    // them comes from js-repliers, split where $names goes.
    const others = Math.max(0, answer.total - names.length);
    const items = names.map(name => name.name);
    if (others) items.push(t('js-repliers-others', { others }));
    let parts;
    try {
      parts = new Intl.ListFormat(root.lang || 'en', { type: 'conjunction' }).formatToParts(items);
    } catch {
      parts = items.flatMap((value, index) => (index ? [{ type: 'literal', value: ', ' }] : []).concat({ type: 'element', value }));
    }
    const MARK = '\u0001';
    const [before, after = ''] = t('js-repliers', { names: MARK }).split(MARK);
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
  async function ask() {
    if (!enabled()) return;
    if (asking) { again = true; return; }
    asking = true;
    try {
      const floors = [...document.querySelectorAll(FLOORS)];
      const ids = [...new Set(floors.map(pid).filter(id => id > 0))];
      const answers = {};
      for (let at = 0; at < ids.length; at += MAX) {
        const chunk = ids.slice(at, at + MAX);
        const response = await fetch(`${base()}/api/repliers?pids=${chunk.join(',')}`, { credentials: 'same-origin' });
        if (!response.ok) throw new Error(String(response.status));
        Object.assign(answers, (await response.json()).repliers || {});
      }
      for (const floor of document.querySelectorAll(FLOORS)) {
        const id = pid(floor);
        if (id) line(floor, answers[String(id)] || null);
      }
    } catch {
      // Left without the lines; the replies stay where they are.
    } finally {
      asking = false;
      if (again) { again = false; ask(); }
    }
  }

  document.addEventListener('gonof:ready', ask);
  document.addEventListener('gonof:swap', ask);
  if (document.readyState !== 'loading') ask();
})();
