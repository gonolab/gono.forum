// The quote-selection behavior module (docs/skins.md, "Behavior modules"): on thread pages whose reply box holds the
// editor, selecting text inside the body of one post that can be quoted (a floor with a Quote action) shows a Quote
// button by the selection (button.quote-selection), as Discourse does. The button puts the selection into the reply
// box where the cursor is, as Markdown: the post reference that Quote writes (`[Quote](post:<pid>)`, which renders as a
// link to the quoted post), then each line of the selection after `> `, then an empty line. It then opens the reply
// box (a link to #reply-editor, which the docked-composer module opens in place and the browser otherwise scrolls to)
// and puts the cursor after the quote. The button goes away with the selection and on Escape; it sits after the post
// body in the markup, so the keyboard reaches it right after the text. Without JavaScript, Quote on the floor quotes
// the whole post.
(() => {
  if (window.gonofBehaviorQuoteSelection) return;
  window.gonofBehaviorQuoteSelection = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('quote-selection');
  const field = () => document.querySelector('#reply-editor textarea');
  // A selection longer than this is cut, so the quote stays a quote.
  const MAX = 2000;
  let button = null;
  let quoted = null;
  let timer = 0;

  function hide() {
    button?.remove();
    button = null;
    quoted = null;
  }
  // The floor and post body the selection lies in, when it lies inside one quotable post body.
  function target(selection) {
    if (!selection || selection.isCollapsed || selection.rangeCount !== 1) return null;
    const range = selection.getRangeAt(0);
    const node = range.commonAncestorContainer;
    const element = node instanceof Element ? node : node.parentElement;
    const prose = element?.closest('.floor .prose');
    const floor = prose?.closest('.floor');
    if (!prose || !floor) return null;
    // The floor's own Quote action, not one of its nested floors'.
    const quote = [...floor.querySelectorAll('a.floor__action--quote')].find(link => link.closest('.floor') === floor);
    const pid = quote ? new URL(quote.href, location.href).searchParams.get('quote') : null;
    if (!pid || !/^\d+$/.test(pid)) return null;
    const text = selection.toString().trim();
    if (!text) return null;
    return { prose, pid, text: text.length > MAX ? `${text.slice(0, MAX)}…` : text, range };
  }
  function show(found) {
    hide();
    quoted = found;
    button = document.createElement('button');
    button.type = 'button';
    button.className = 'quote-selection';
    button.dataset.enhanced = 'quote-selection';
    button.textContent = t('js-quote-selection');
    // Keep the selection while the button is pressed.
    button.addEventListener('mousedown', event => event.preventDefault());
    button.addEventListener('click', insert);
    found.prose.after(button);
    // By the end of the selection, inside the page.
    const rects = found.range.getClientRects();
    const last = rects[rects.length - 1] || found.range.getBoundingClientRect();
    const parent = (button.offsetParent || document.body).getBoundingClientRect();
    const rtl = getComputedStyle(found.prose).direction === 'rtl';
    const width = button.offsetWidth;
    let inline = rtl ? parent.right - last.left : last.right - parent.left;
    inline = Math.max(0, Math.min(inline - width / 2, parent.width - width));
    button.style.insetBlockStart = `${Math.round(last.bottom - parent.top + 6)}px`;
    button.style.insetInlineStart = `${Math.round(inline)}px`;
  }
  function insert() {
    const textarea = field();
    if (!quoted || !textarea) return;
    const lines = quoted.text.split(/\r?\n/).map(line => (line ? `> ${line}` : '>'));
    const before = textarea.value.slice(0, textarea.selectionStart);
    const lead = before && !before.endsWith('\n\n') ? (before.endsWith('\n') ? '\n' : '\n\n') : '';
    const text = `${lead}[${t('js-quote-selection')}](post:${quoted.pid})\n${lines.join('\n')}\n\n`;
    textarea.setRangeText(text, textarea.selectionStart, textarea.selectionEnd, 'end');
    textarea.dispatchEvent(new Event('input', { bubbles: true }));
    getSelection()?.removeAllRanges();
    hide();
    // Opens the docked reply box, or scrolls to the inline one.
    const link = document.createElement('a');
    link.href = `${location.pathname}${location.search}#reply-editor`;
    link.hidden = true;
    document.body.append(link);
    link.click();
    link.remove();
    textarea.focus({ preventScroll: root.hasAttribute('data-composer-dock') });
  }
  function update() {
    if (!enabled() || !field()) { hide(); return; }
    const found = target(getSelection());
    if (!found) {
      // Focus on the button keeps it while the selection is gone.
      if (button && document.activeElement !== button) hide();
      return;
    }
    if (quoted && quoted.pid === found.pid && quoted.text === found.text && button) return;
    show(found);
  }

  document.addEventListener('selectionchange', () => {
    clearTimeout(timer);
    timer = setTimeout(update, 200);
  });
  document.addEventListener('keydown', event => {
    if (event.key === 'Escape' && button) hide();
  });
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) hide(); });
})();
