// The infinite-scroll behavior module (docs/skins.md, "Behavior modules"): on thread lists and thread pages, the next
// page's rows or floors are added below the current ones as the reader nears the page links, until the last page.
// The page links stay, updated to the furthest page added, so the reader can still jump; without JavaScript, or when
// a page fails to load, they are the way on as before. The pages are fetched as HTMX requests (so a thread page
// fetched this way is not counted as a view) and added with htmx.swap, which processes the new rows and fires the
// usual htmx:afterSettle, so unread marks and the other scripts reach them. A list's last page brings its end
// (p.list-end) along.
(() => {
  const module = window.gonofModule?.('infinite-scroll', { start: (scope, { reason }) => { if (reason === 'ready') start(); } });
  if (!module) return;
  const root = document.documentElement;
  const enabled = module.enabled;
  // What a page adds: its rows, and the page links after them.
  const KINDS = [
    { list: '[data-scroll-list]', rows: '[data-scroll-list] > li[data-thread-id]', pager: '.listing__main > .pager', end: '.listing__main > .list-end' },
    { list: '#topic-replies .rows--posts', rows: '#topic-replies .rows--posts > li.floor', pager: '#topic-replies .replies-pane__pager > .pager' },
  ];
  let observer = null;
  let loading = false;

  // The link to the page after the current one, from the page links; null on the last page.
  function nextLink(pager) {
    const items = [...pager.querySelectorAll('a.pager__item')];
    const current = items.findIndex(item => item.getAttribute('aria-current') === 'page');
    if (current < 0) return null;
    const number = Number(items[current].textContent.trim());
    const next = items[current + 1];
    return next && Number(next.textContent.trim()) === number + 1 ? next : null;
  }

  async function load(kind, list, pager) {
    const link = nextLink(pager);
    if (!link || loading) return;
    loading = true;
    try {
      const response = await fetch(link.href, { credentials: 'same-origin', headers: { 'HX-Request': 'true' } });
      if (!response.ok || !(response.headers.get('content-type') || '').includes('text/html')) throw new Error('not a page');
      const html = await response.text();
      const page = new DOMParser().parseFromString(html, 'text/html');
      // The rows of another page than the one asked for (a redirect to the first page, say) are not added.
      if (!page.querySelector(kind.rows)) throw new Error('no rows');
      if (!list.isConnected) return;
      htmx.swap(list, html, { swapStyle: 'beforeend', swapDelay: 0, settleDelay: 0, ignoreTitle: true }, { select: kind.rows });
      const replies = document.getElementById('topic-replies');
      const fetched = page.getElementById('topic-replies');
      if (replies && fetched) {
        // What the reader has now reached, for the unread marks (site.js), and the thread's highest floor.
        replies.dataset.readThrough = fetched.dataset.readThrough || replies.dataset.readThrough;
        replies.dataset.lastPosition = fetched.dataset.lastPosition || replies.dataset.lastPosition;
      }
      const after = page.querySelector(kind.pager);
      if (after) {
        const adopted = document.adoptNode(after);
        pager.replaceWith(adopted);
        htmx.process(adopted);
        watch(kind, list, adopted);
      } else {
        pager.remove();
      }
      // The list's end, which its last page carries (docs/skins.md, "Optional elements").
      const end = kind.end && page.querySelector(kind.end);
      if (end && !document.querySelector(kind.end)) list.closest('.listing__main')?.append(document.adoptNode(end));
    } catch {
      // The page links stay as they were; the reader can follow them.
      observer?.disconnect();
    } finally {
      loading = false;
    }
  }

  function watch(kind, list, pager) {
    observer?.disconnect();
    if (!nextLink(pager)) return;
    observer = new IntersectionObserver(entries => {
      if (entries.some(entry => entry.isIntersecting)) load(kind, list, pager);
    }, { rootMargin: '0px 0px 600px 0px' });
    observer.observe(pager);
  }

  function start() {
    observer?.disconnect();
    observer = null;
    if (!enabled() || !window.htmx || !('IntersectionObserver' in window)) return;
    for (const kind of KINDS) {
      const list = document.querySelector(kind.list);
      const pager = document.querySelector(kind.pager);
      if (list && pager) { watch(kind, list, pager); return; }
    }
  }

  // A boosted navigation watches the new page's links, or stops watching where the new page does not load the
  // module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
})();
