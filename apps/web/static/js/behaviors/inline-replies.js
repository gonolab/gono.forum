// The inline-replies behavior module (docs/skins.md, "Behavior modules"): in a thread's flat view, the link under a
// post that has replies of its own (a.floor__replies, which the server writes as an optional element pointing at the
// post in the nested view) opens those replies under the post instead of leaving the page, and closes them again.
// The replies come from the nested view's page, fetched as an HTMX request (not counted as a view) and added with
// htmx.swap, so the other modules and scripts reach them; their floors lose their ids, which the flat view's own
// floors keep. The nested view's page links for long reply lists come along and lead there. Without JavaScript the
// link opens the nested view.
(() => {
  if (window.gonofBehaviorInlineReplies) return;
  window.gonofBehaviorInlineReplies = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('inline-replies');
  let counter = 0;

  function label(link, open) {
    link.setAttribute('aria-expanded', String(open));
    link.textContent = t(open ? 'js-replies-hide' : 'js-replies-show');
  }

  async function open(link) {
    const floor = link.closest('.floor');
    const position = floor?.id.match(/^floor-(\d+)$/)?.[1];
    if (!floor || !position || link.dataset.loading) return;
    let box = link.nextElementSibling?.classList.contains('floor__inline-replies') ? link.nextElementSibling : null;
    if (box) {
      box.hidden = !box.hidden;
      label(link, !box.hidden);
      return;
    }
    link.dataset.loading = 'true';
    try {
      const response = await fetch(link.href, { credentials: 'same-origin', headers: { 'HX-Request': 'true' } });
      if (!response.ok || !(response.headers.get('content-type') || '').includes('text/html')) throw new Error('not a page');
      const html = await response.text();
      const page = new DOMParser().parseFromString(html, 'text/html');
      const selector = `#floor-${position} > .row-body > :is(.sub-replies, .pager--compact)`;
      if (!page.querySelector(selector)) throw new Error('no replies');
      box = document.createElement('div');
      box.className = 'floor__inline-replies';
      box.id = `inline-replies-${++counter}`;
      link.after(box);
      link.setAttribute('aria-controls', box.id);
      htmx.swap(box, html, { swapStyle: 'innerHTML', swapDelay: 0, settleDelay: 0, ignoreTitle: true }, {
        select: selector,
        // The flat view keeps its own floors' ids; the copies here go without theirs.
        afterSwapCallback: () => {
          for (const element of box.querySelectorAll('[id]')) element.removeAttribute('id');
        },
      });
      label(link, true);
    } catch {
      // The link still leads to the nested view.
      window.location.href = link.href;
    } finally {
      delete link.dataset.loading;
    }
  }

  function start() {
    if (!enabled()) return;
    for (const link of document.querySelectorAll('a.floor__replies:not([data-enhanced])')) {
      link.dataset.enhanced = 'inline-replies';
      label(link, false);
    }
  }

  document.addEventListener('click', event => {
    const link = event.target.closest?.('a.floor__replies[data-enhanced="inline-replies"]');
    if (!link || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    event.stopPropagation();
    open(link);
  }, true);
  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', start);
  if (document.readyState !== 'loading') start();
})();
