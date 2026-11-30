// The last-visit behavior module (docs/skins.md, "Behavior modules"): a list of threads marks where the reader's last
// visit ended, as Discourse's "last visit" line does. This browser keeps when the reader last opened a page here
// (localStorage, gonof:visit); a page opened more than an hour after that starts a new visit, and the previous visit's
// last page becomes the mark. On the newest-replies list of the home page and of a board (no other sort, no
// category), the line (li.last-visit, its words for screen readers too) goes before the first thread, pinned threads
// aside, whose last activity (time.row-meta__time) is older than the mark, when newer threads stand above it; rows
// that arrive later (the next page) are looked at too, until the line is placed. Without JavaScript, or where storage
// is refused, there is no line.
(() => {
  if (window.gonofBehaviorLastVisit) return;
  window.gonofBehaviorLastVisit = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('last-visit');
  const KEY = 'gonof:visit';
  const SESSION = 60 * 60 * 1000;
  let mark = 0;

  // Records this page view and returns the previous visit's end, 0 when there is none.
  function visit() {
    const now = Date.now();
    try {
      const stored = JSON.parse(localStorage.getItem(KEY) || 'null');
      const last = Number(stored?.last) || 0;
      let previous = Number(stored?.previous) || 0;
      if (last && now - last > SESSION) previous = last;
      localStorage.setItem(KEY, JSON.stringify({ last: now, previous }));
      return previous;
    } catch {
      return 0;
    }
  }
  function newest() {
    const data = (() => { try { return JSON.parse(document.getElementById('gonof-page')?.textContent || '{}'); } catch { return {}; } })();
    if (!['home', 'board'].includes(data.type)) return false;
    const params = new URLSearchParams(location.search);
    return (!params.get('sort') || params.get('sort') === 'latest') && !params.get('category');
  }
  function place() {
    const list = document.querySelector('[data-scroll-list]');
    if (!mark || !list || list.querySelector(':scope > .last-visit')) return;
    let newer = false;
    for (const row of list.querySelectorAll(':scope > li[data-thread-id]')) {
      if (row.classList.contains('rows__item--pinned')) continue;
      const at = Date.parse(row.querySelector('time.row-meta__time')?.getAttribute('datetime') || '');
      if (Number.isNaN(at)) continue;
      if (at > mark) { newer = true; continue; }
      if (!newer) return;
      const line = document.createElement('li');
      line.className = 'last-visit';
      const words = document.createElement('span');
      words.textContent = t('js-last-visit');
      line.append(words);
      row.before(line);
      return;
    }
  }
  function start() {
    if (!enabled()) return;
    mark = visit();
    if (newest()) place();
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', event => {
    if (event.detail?.target === document.body) start();
    else if (enabled() && newest()) place();
  });
  if (document.readyState !== 'loading') start();
})();
