// The online-status behavior module (docs/skins.md, "Behavior modules"): on thread pages, the avatar of each post
// whose author is online gets a dot. It asks `/api/presence` about the page's authors (their ids from the author
// links, `/space/<uid>`), which answers only for members whose space this visitor may see, as the profile page shows
// their presence; the floor's `.row-avatar` is then marked `data-online`, which behaviors.css draws. The marks follow
// floors added later (a reply posted in place, the next page of infinite-scroll), asking only about new authors.
(() => {
  if (window.gonofBehaviorOnlineStatus) return;
  window.gonofBehaviorOnlineStatus = true;
  const root = document.documentElement;
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('online-status');
  const base = () => root.dataset.base || '';
  const FLOORS = 'article.thread .floor, #topic-replies .floor';
  const MAX = 50;
  // Answers of this page: uid -> online.
  let known = new Map();

  function author(floor) {
    // The floor's own byline comes before the nested replies it holds.
    const link = floor.querySelector('.row-author[href]');
    const match = link?.getAttribute('href')?.match(/\/space\/(\d+)(?:[/?#]|$)/);
    return match ? Number(match[1]) : 0;
  }
  function mark() {
    for (const floor of document.querySelectorAll(FLOORS)) {
      const avatar = floor.querySelector(':scope > .row-avatar');
      const uid = author(floor);
      if (!avatar || !uid || !known.has(uid)) continue;
      if (known.get(uid)) avatar.setAttribute('data-online', '');
      else avatar.removeAttribute('data-online');
    }
  }
  async function ask() {
    if (!enabled()) return;
    const asked = [...new Set([...document.querySelectorAll(FLOORS)].map(author))]
      .filter(uid => uid > 0 && !known.has(uid))
      .slice(0, MAX);
    if (!asked.length) { mark(); return; }
    for (const uid of asked) known.set(uid, false);
    try {
      const response = await fetch(`${base()}/api/presence?uids=${asked.join(',')}`, { credentials: 'same-origin' });
      if (!response.ok) return;
      const answer = await response.json();
      for (const uid of Array.isArray(answer?.online) ? answer.online : []) {
        if (Number.isSafeInteger(uid)) known.set(uid, true);
      }
    } catch {
      return;
    }
    mark();
  }

  document.addEventListener('gonof:ready', ask);
  document.addEventListener('gonof:swap', event => {
    if (event.detail?.target === document.body) known = new Map();
    ask();
  });
  if (document.readyState !== 'loading') ask();
})();
