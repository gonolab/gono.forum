// The header-title behavior module (docs/skins.md, "Behavior modules"): on thread pages, once the thread's title has
// scrolled up under the header, the header shows it, as Discourse's header does: div.header-title after the brand,
// with a link that goes back up to the title (a.header-title__link) and the thread's board badge (a.board-chip in
// span.header-title__board, with the thread's data-board, when the page has one). <html data-header-title> is set
// while it shows, which behaviors.css reads; the element is hidden, and out of the tab order, the rest of the time.
// Without JavaScript, or where the header is not sticky, nothing changes.
(() => {
  const module = window.gonofModule?.('header-title', { start: (scope, { reason }) => { if (reason === 'ready') start(); } });
  if (!module) return;
  const root = document.documentElement;
  const enabled = module.enabled;
  const reduced = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
  let observer = null;

  function stop() {
    observer?.disconnect();
    observer = null;
    document.querySelector('.header-title')?.remove();
    root.removeAttribute('data-header-title');
  }
  function start() {
    stop();
    const title = document.getElementById('thread-title');
    const masthead = document.querySelector('.masthead');
    const brand = masthead?.querySelector('.masthead__brand');
    if (!enabled() || !title || !brand || !('IntersectionObserver' in window)) return;
    const box = document.createElement('div');
    box.className = 'header-title';
    box.dataset.enhanced = 'header-title';
    const link = document.createElement('a');
    link.className = 'header-title__link';
    link.href = '#thread-title';
    link.textContent = title.textContent.trim();
    link.addEventListener('click', event => {
      event.preventDefault();
      scrollTo({ top: 0, behavior: reduced() ? 'auto' : 'smooth' });
      if (!title.hasAttribute('tabindex')) title.setAttribute('tabindex', '-1');
      title.focus({ preventScroll: true });
    });
    box.append(link);
    const board = document.querySelector('.thread-head__board .board-chip');
    if (board) {
      const holder = document.createElement('span');
      holder.className = 'header-title__board';
      // The board's color and glyph variables come with its data-board (docs/skins.md, "Board colors and glyphs").
      const fid = board.closest('[data-board]')?.dataset.board;
      if (fid) holder.dataset.board = fid;
      const chip = board.cloneNode(true);
      chip.removeAttribute('id');
      holder.append(chip);
      box.append(holder);
    }
    brand.after(box);
    // The title is out of sight once it has gone up under the sticky header.
    observer = new IntersectionObserver(([entry]) => {
      const above = !entry.isIntersecting && entry.boundingClientRect.top < entry.rootBounds?.top + 1;
      root.toggleAttribute('data-header-title', above);
    }, { rootMargin: `-${masthead.offsetHeight}px 0px 0px 0px` });
    observer.observe(title);
  }

  // A boosted navigation shows the new page's title, or takes the old one away where the new page does not load
  // the module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
})();
