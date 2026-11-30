// The floor-position behavior module (docs/skins.md, "Behavior modules"): on thread pages with a thread.outline block
// in its timeline view, narrow screens (behaviors.css shows it at 760px and below) get a button floating at the
// bottom of the window (button.floor-position) that says which floor is being read out of how many ("3 / 11"), as
// Discourse's phone layout does. Pressing it opens the timeline over the page: the aside's outline block moves into a
// sheet along the bottom of the window (div.floor-position__sheet, which no skin styles) and <html
// data-floor-position-open> is set; pressing it again, Escape, a click outside or following a link in the sheet puts
// the block back and closes it. The floor being read is the timeline's: the last floor whose top has passed the
// reading line under the header, or the last floor at the end of the page; the count is the thread's highest floor
// (#topic-replies data-last-position). Without JavaScript nothing is added.
(() => {
  const module = window.gonofModule?.('floor-position', {
    start: (scope, { reason }) => {
      if (reason === 'ready') start();
      else schedule();
    },
  });
  if (!module) return;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = module.enabled;
  let button = null;
  let sheet = null;
  let mark = null;
  let frame = 0;

  const outline = () => document.querySelector('.block--thread-outline');
  const stickyTop = () => (window.gonofStickyTop ? window.gonofStickyTop() : 0);
  // As the timeline module reads it.
  function reading() {
    const floors = [...document.querySelectorAll('#main [id^="floor-"]')];
    if (!floors.length) return 1;
    const line = stickyTop() + 24;
    const atEnd = scrollY + innerHeight >= document.documentElement.scrollHeight - 2;
    const passed = floors.filter(element => element.getBoundingClientRect().top <= line);
    const floor = atEnd ? floors[floors.length - 1] : passed[passed.length - 1] || floors[0];
    return Number(floor.id.slice('floor-'.length)) || 1;
  }
  function update() {
    frame = 0;
    if (!button) return;
    const last = Number(document.getElementById('topic-replies')?.dataset.lastPosition) || 0;
    const position = reading();
    const total = Math.max(last, position);
    button.querySelector('.floor-position__value').textContent = `${position} / ${total}`;
    button.setAttribute('aria-label', t('js-floor-position', { position, total }));
  }
  function schedule() {
    if (!frame) frame = requestAnimationFrame(update);
  }
  function setOpen(open) {
    if (!button || !sheet) return;
    const block = outline();
    if (open && block && !sheet.contains(block)) {
      mark = document.createComment('floor-position');
      block.before(mark);
      sheet.append(block);
    } else if (!open && mark && block) {
      mark.replaceWith(block);
      mark = null;
    }
    sheet.hidden = !open;
    root.toggleAttribute('data-floor-position-open', open);
    button.setAttribute('aria-expanded', String(open));
    // The timeline measures itself again where it now is.
    dispatchEvent(new Event('resize'));
  }
  function start() {
    if (mark) setOpen(false);
    button?.remove();
    sheet?.remove();
    button = null;
    sheet = null;
    mark = null;
    root.removeAttribute('data-floor-position-open');
    const block = outline();
    if (!enabled() || !block || !document.getElementById('topic-replies')) return;
    sheet = document.createElement('div');
    sheet.className = 'floor-position__sheet';
    sheet.id = 'floor-position-sheet';
    sheet.hidden = true;
    button = document.createElement('button');
    button.type = 'button';
    button.className = 'floor-position';
    button.dataset.enhanced = 'floor-position';
    button.setAttribute('aria-controls', sheet.id);
    button.setAttribute('aria-expanded', 'false');
    const value = document.createElement('span');
    value.className = 'floor-position__value';
    value.setAttribute('aria-hidden', 'true');
    button.append(value);
    button.addEventListener('click', () => setOpen(!root.hasAttribute('data-floor-position-open')));
    document.body.append(button, sheet);
    update();
  }

  addEventListener('scroll', schedule, { passive: true });
  addEventListener('resize', schedule);
  document.addEventListener('click', event => {
    if (!button || !root.hasAttribute('data-floor-position-open')) return;
    const target = event.target instanceof Element ? event.target : null;
    if (!target || button.contains(target)) return;
    // A link in the sheet (a floor or a page) closes it on its way; a click elsewhere closes it too.
    if (!sheet?.contains(target) || target.closest('a[href]')) setOpen(false);
  });
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape' || !button || !root.hasAttribute('data-floor-position-open')) return;
    setOpen(false);
    button.focus();
  });
  // A boosted navigation starts again, or takes the button away where the new page does not load the module.
  document.addEventListener('gonof:swap', event => { if (event.detail?.target === document.body) start(); });
})();
