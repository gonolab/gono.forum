// The share behavior module (docs/skins.md, "Behavior modules"): on thread pages, a Share button after the Reply
// button of the thread-reply block (or among the thread's tools, div.thread-tools, where the page has no such block:
// in the thread head, or after the floors under frame.thread_actions_foot). It hands the
// thread's address and title to the system's share sheet where the browser has one, and otherwise copies the address
// and says so in a status line beside the button; where copying is refused too, the line shows the address to copy by
// hand. The address is the page's canonical one, without the reader's query or position. Without JavaScript there is
// no button.
(() => {
  if (window.gonofBehaviorShare) return;
  window.gonofBehaviorShare = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('share');

  function address() {
    const canonical = document.querySelector('link[rel="canonical"]')?.href;
    return canonical || `${location.origin}${location.pathname}`;
  }
  async function share(button, status) {
    const url = address();
    const title = document.getElementById('thread-title')?.textContent.trim() || document.title;
    if (navigator.share) {
      try {
        await navigator.share({ title, url });
        return;
      } catch (error) {
        // The reader closed the sheet.
        if (error?.name === 'AbortError') return;
      }
    }
    clearTimeout(Number(status.dataset.timer || 0));
    try {
      await navigator.clipboard.writeText(url);
      status.textContent = t('js-share-copied');
    } catch {
      status.textContent = t('js-share-copy-by-hand', { url });
    }
    status.dataset.timer = String(setTimeout(() => { status.textContent = ''; }, 6000));
    button.focus();
  }
  function start() {
    if (!enabled() || document.querySelector('.share[data-enhanced="share"]')) return;
    const reply = document.querySelector('.block-reply');
    const tools = document.querySelector('.thread-tools');
    const host = reply || tools;
    if (!host || !document.getElementById('thread-title')) return;
    const box = document.createElement('div');
    box.className = 'share';
    box.dataset.enhanced = 'share';
    const button = document.createElement('button');
    button.type = 'button';
    button.className = reply ? 'button button--secondary button--block share__button' : 'button button--small button--secondary share__button';
    const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.8');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    svg.setAttribute('focusable', 'false');
    for (const [cx, cy] of [[18, 5], [6, 12], [18, 19]]) {
      const circle = document.createElementNS('http://www.w3.org/2000/svg', 'circle');
      circle.setAttribute('cx', String(cx));
      circle.setAttribute('cy', String(cy));
      circle.setAttribute('r', '2.5');
      svg.append(circle);
    }
    const path = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    path.setAttribute('d', 'm8.2 10.8 7.6-4.4M8.2 13.2l7.6 4.4');
    svg.append(path);
    const label = document.createElement('span');
    label.textContent = t('js-share');
    button.append(svg, label);
    const status = document.createElement('p');
    status.className = 'share__status';
    status.setAttribute('role', 'status');
    button.addEventListener('click', () => share(button, status));
    box.append(button, status);
    host.append(box);
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
  if (document.readyState !== 'loading') start();
})();
