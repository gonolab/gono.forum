// The online-status behavior module (docs/skins.md, "Behavior modules"): on thread pages, the avatar of each post
// gets a dot, green where its author is online and grey where not. It asks `/api/presence` about the page's authors
// (their ids from the author links, `/space/<uid>`), which names as online only members whose space this visitor may
// see, as the profile page shows their presence; the floor's `.row-avatar` is then marked `data-online` or
// `data-offline`, which behaviors.css draws. Deleted accounts, which have no author link, get no dot. The marks
// follow floors added later (a reply posted in place, the next page of infinite-scroll), asking only about new
// authors.
(() => {
  if (window.gonofBehaviorOnlineStatus) return;
  window.gonofBehaviorOnlineStatus = true;
  const root = document.documentElement;
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('online-status');
  const base = () => root.dataset.base || '';
  const FLOORS = 'article.thread .floor, #topic-replies .floor';
  const MAX = 50;
  // Answers of this page: uid -> online; and the ids a request is out for.
  let known = new Map();
  const pending = new Set();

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
      avatar.toggleAttribute('data-online', known.get(uid));
      avatar.toggleAttribute('data-offline', !known.get(uid));
    }
  }
  async function ask() {
    if (!enabled()) return;
    const asked = [...new Set([...document.querySelectorAll(FLOORS)].map(author))]
      .filter(uid => uid > 0 && !known.has(uid) && !pending.has(uid))
      .slice(0, MAX);
    if (!asked.length) { mark(); return; }
    const answers = known;
    for (const uid of asked) pending.add(uid);
    try {
      const response = await fetch(`${base()}/api/presence?uids=${asked.join(',')}`, { credentials: 'same-origin' });
      const answer = response.ok ? await response.json() : null;
      // Only an answer marks anyone: after a failed request the avatars keep no dot and are asked about again later.
      if (!answer || answers !== known) return;
      const online = new Set(Array.isArray(answer.online) ? answer.online : []);
      for (const uid of asked) known.set(uid, online.has(uid));
    } catch {
      return;
    } finally {
      for (const uid of asked) pending.delete(uid);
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
