// The new-threads behavior module (docs/skins.md, "Behavior modules"): on the first page of a thread list (the home
// page and board pages, not search), the list's first page is fetched again every minute while the page is in view,
// as an HTMX request like the infinite-scroll module's pages. When it holds threads the page does not show, or whose
// last activity is newer than the page shows, a button above the list says how many, as Discourse's "new or updated
// topics", and loads the list again when pressed (a boosted link to the same address). The button sits in a polite
// live region (div.new-threads, role="status"), so screen readers hear the count. Pinned rows are not counted. A fetch
// that fails leaves the notice as it was. Without JavaScript the list stays as it was loaded.
(() => {
  const module = window.gonofModule?.('new-threads', { start: (scope, { reason }) => { if (reason === 'ready') start(); } });
  if (!module) return;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = module.enabled;
  const base = () => root.dataset.base || '';
  const INTERVAL = 60 * 1000;
  const ROWS = '.rows--topics > .rows__item[data-thread-id]:not(.rows__item--pinned)';
  let region = null;
  let timer = 0;
  let checked = 0;
  let busy = false;

  // The list's first page, where the page shows one.
  function first() {
    if (!enabled() || location.pathname.startsWith(`${base()}/search`)) return null;
    if (!document.querySelector('.list-toolbar') || !document.querySelector('.rows--topics')) return null;
    const url = new URL(location.href);
    const page = url.searchParams.get('page');
    if (page && page !== '1') return null;
    url.hash = '';
    return url;
  }
  const stamp = row => Date.parse(row.querySelector('time.row-meta__time')?.getAttribute('datetime') || '') || 0;

  function show(count, url) {
    if (!region?.isConnected) return;
    if (!count) { region.replaceChildren(); return; }
    let button = region.querySelector('.new-threads__button');
    if (!button) {
      button = document.createElement('button');
      button.type = 'button';
      button.className = 'new-threads__button';
      button.addEventListener('click', () => {
        const link = document.createElement('a');
        link.href = url.href;
        link.hidden = true;
        document.body.append(link);
        link.click();
        link.remove();
      });
      region.append(button);
    }
    button.textContent = t('js-new-threads', { count });
  }
  async function check() {
    const url = first();
    if (!url || busy || document.visibilityState !== 'visible') return;
    busy = true;
    checked = Date.now();
    try {
      const response = await fetch(url, { credentials: 'same-origin', headers: { 'HX-Request': 'true' } });
      if (!response.ok || !(response.headers.get('content-type') || '').includes('text/html')) return;
      const page = new DOMParser().parseFromString(await response.text(), 'text/html');
      const known = new Map([...document.querySelectorAll(ROWS)].map(row => [row.dataset.threadId, stamp(row)]));
      const fresh = [...page.querySelectorAll(ROWS)].filter(row => {
        const seen = known.get(row.dataset.threadId);
        return seen === undefined || stamp(row) > seen;
      }).length;
      show(fresh, url);
    } catch {
      // The next check tries again.
    } finally {
      busy = false;
    }
  }
  function start() {
    clearInterval(timer);
    timer = 0;
    region?.remove();
    region = null;
    if (!first()) return;
    region = document.createElement('div');
    region.className = 'new-threads';
    region.dataset.enhanced = 'new-threads';
    region.setAttribute('role', 'status');
    document.querySelector('.rows--topics').before(region);
    checked = Date.now();
    timer = setInterval(check, INTERVAL);
  }

  // A boosted navigation starts again, or stops the checks where the new page does not load the module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  // Back in view after a while: check at once.
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'visible' && timer && Date.now() - checked >= INTERVAL) check();
  });
})();
