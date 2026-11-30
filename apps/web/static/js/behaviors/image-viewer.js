// The image-viewer behavior module (docs/skins.md, "Behavior modules"): an image in a post (img in div.prose, at least
// 64px wide as drawn, not an emoji) opens over the page at full size when pressed, as Discourse's lightbox opens its
// images, instead of following a link around it to the file. The viewer is a modal dialog (dialog.image-viewer,
// named by the image's alt text) holding the image, its alt text as a caption and a close button; Escape, the
// button or a press outside the image closes it, and the focus goes back to what opened it. Images get a zoom
// cursor and a keyboard way in: each is marked data-enhanced and its link (or the image itself, given tabindex="0"
// and role="button") opens the viewer with Enter. Without JavaScript images and their links are as they were.
(() => {
  if (window.gonofBehaviorImageViewer) return;
  window.gonofBehaviorImageViewer = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('image-viewer');
  let viewer = null;
  let opener = null;

  function dialog() {
    if (viewer?.isConnected) return viewer;
    viewer = document.createElement('dialog');
    viewer.className = 'image-viewer';
    const figure = document.createElement('figure');
    figure.className = 'image-viewer__figure';
    const image = document.createElement('img');
    image.className = 'image-viewer__image';
    image.alt = '';
    const caption = document.createElement('figcaption');
    caption.className = 'image-viewer__caption';
    figure.append(image, caption);
    const close = document.createElement('button');
    close.type = 'button';
    close.className = 'image-viewer__close';
    close.setAttribute('aria-label', t('js-image-viewer-close'));
    close.title = t('js-image-viewer-close');
    close.textContent = '×';
    viewer.append(close, figure);
    close.addEventListener('click', () => viewer.close());
    // A press on the backdrop or around the image closes it.
    viewer.addEventListener('click', event => { if (event.target === viewer || event.target === figure) viewer.close(); });
    viewer.addEventListener('close', () => { if (opener?.isConnected) opener.focus(); opener = null; });
    document.body.append(viewer);
    return viewer;
  }
  // The address to show: the file a link around the image leads to, when it is an image, else the image's own.
  function source(img) {
    const link = img.closest('a[href]');
    const href = link?.getAttribute('href') || '';
    return link && /\/media\/\d+|\.(png|jpe?g|gif|webp|avif)(\?|#|$)/i.test(href) ? link.href : img.currentSrc || img.src;
  }
  function open(img, from) {
    const box = dialog();
    const image = box.querySelector('.image-viewer__image');
    image.src = source(img);
    image.alt = img.alt || '';
    const caption = box.querySelector('.image-viewer__caption');
    caption.textContent = img.alt || '';
    caption.hidden = !img.alt;
    box.setAttribute('aria-label', img.alt || t('js-image-viewer'));
    opener = from;
    box.showModal();
    box.querySelector('.image-viewer__close').focus();
  }
  function viewable(img) {
    return img.matches('.prose img:not(.emoji)') && !img.closest('.write-preview, .topic-embed, .video-embed') && img.getBoundingClientRect().width >= 64;
  }
  function enhance(scope) {
    if (!enabled()) return;
    const host = scope instanceof Element || scope instanceof Document ? scope : document;
    for (const img of host.querySelectorAll('.prose img:not([data-enhanced])')) {
      const mark = () => {
        if (img.dataset.enhanced || !viewable(img)) return;
        img.dataset.enhanced = 'image-viewer';
        if (!img.closest('a[href]')) {
          img.tabIndex = 0;
          img.setAttribute('role', 'button');
          img.setAttribute('aria-label', img.alt ? t('js-image-viewer-open', { alt: img.alt }) : t('js-image-viewer'));
        }
      };
      if (img.complete) mark(); else img.addEventListener('load', mark, { once: true });
    }
  }

  // Capture phase: before a boosted link around the image is followed.
  document.addEventListener('click', event => {
    if (!enabled() || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const img = event.target instanceof Element ? event.target.closest('img[data-enhanced="image-viewer"]') : null;
    if (!img) return;
    event.preventDefault();
    event.stopPropagation();
    open(img, img.closest('a[href]') || img);
  }, true);
  document.addEventListener('keydown', event => {
    if (!enabled() || event.key !== 'Enter') return;
    const target = event.target instanceof Element ? event.target : null;
    const img = target?.matches('img[data-enhanced="image-viewer"]') ? target : target?.matches('a[href]') ? target.querySelector(':scope > img[data-enhanced="image-viewer"]') : null;
    if (!img) return;
    event.preventDefault();
    open(img, target);
  }, true);
  document.addEventListener('gonof:ready', () => enhance(document));
  document.addEventListener('gonof:swap', () => enhance(document));
  if (document.readyState !== 'loading') enhance(document);
})();
