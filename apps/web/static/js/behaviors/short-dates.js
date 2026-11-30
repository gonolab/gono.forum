// The short-dates behavior module (docs/skins.md, "Behavior modules"): times are written as Discourse writes them in
// lists and posts. Each past time on the page (a <time> with a date and a time in its datetime, outside post bodies and
// forms) reads "now", "5 min", "3 h" or "2 d" up to 30 days back, then the day without the year ("Aug 28") within this
// year and the month with the year ("Jan 2025") before it, in the page's language and the reader's time zone. The
// server's words stay in the title, where the element had none, and the element gets data-short-date; the times are
// written again each minute. Future times (deadlines) and dates without a time keep the server's words. A timeline
// (the timeline module) reads as Discourse's: its first end and the date on its handle (span.timeline__date[data-at])
// are the day ("Sep 29", with the year before this year), its last end how long ago ("3 days ago"). Without
// JavaScript the server's words stay.
(() => {
  if (window.gonofBehaviorShortDates) return;
  window.gonofBehaviorShortDates = true;
  const root = document.documentElement;
  const t = (key, args) => (window.gonofText ? window.gonofText(key, args) : key);
  const enabled = () => (root.dataset.behaviors || '').split(' ').includes('short-dates');
  const MINUTE = 60 * 1000;
  const DAY = 24 * 60 * MINUTE;
  let timer = 0;

  function format(at, now) {
    const elapsed = now - at.getTime();
    if (elapsed < MINUTE) return t('js-short-now');
    if (elapsed < 60 * MINUTE) return t('js-short-minutes', { n: Math.floor(elapsed / MINUTE) });
    if (elapsed < DAY) return t('js-short-hours', { n: Math.floor(elapsed / (60 * MINUTE)) });
    if (elapsed < 30 * DAY) return t('js-short-days', { n: Math.floor(elapsed / DAY) });
    const lang = root.lang || undefined;
    if (at.getFullYear() === new Date(now).getFullYear()) return new Intl.DateTimeFormat(lang, { month: 'short', day: 'numeric' }).format(at);
    return new Intl.DateTimeFormat(lang, { year: 'numeric', month: 'short' }).format(at);
  }

  // The day, with the year before this year: a timeline's first end and handle.
  function day(at, now) {
    const lang = root.lang || undefined;
    const year = at.getFullYear() === new Date(now).getFullYear() ? {} : { year: 'numeric' };
    return new Intl.DateTimeFormat(lang, { ...year, month: 'short', day: 'numeric' }).format(at);
  }
  // How long ago, up to 30 days, then the day: a timeline's last end.
  function ago(at, now) {
    const elapsed = now - at.getTime();
    if (elapsed >= 30 * DAY) return day(at, now);
    const relative = new Intl.RelativeTimeFormat(root.lang || undefined, { numeric: 'auto' });
    if (elapsed < 60 * MINUTE) return relative.format(-Math.floor(elapsed / MINUTE), 'minute');
    if (elapsed < DAY) return relative.format(-Math.floor(elapsed / (60 * MINUTE)), 'hour');
    return relative.format(-Math.floor(elapsed / DAY), 'day');
  }
  function handle(span) {
    const at = new Date(span.dataset.at || '');
    if (!enabled() || Number.isNaN(at.getTime())) return;
    const text = day(at, Date.now());
    if (span.textContent !== text) span.textContent = text;
  }

  function write(scope) {
    if (!enabled()) return;
    const now = Date.now();
    const host = scope instanceof Element || scope instanceof Document ? scope : document;
    const times = host instanceof Element && host.matches('time[datetime]') ? [host] : host.querySelectorAll('time[datetime]');
    for (const time of times) {
      const value = time.getAttribute('datetime') || '';
      if (!value.includes('T') || time.closest('.prose, form, [contenteditable], [data-countdown]')) continue;
      const at = new Date(value);
      if (Number.isNaN(at.getTime()) || at.getTime() > now + MINUTE) continue;
      if (!time.hasAttribute('data-short-date')) {
        time.setAttribute('data-short-date', '');
        if (!time.title) time.title = time.textContent.trim();
      }
      const end = time.closest('.timeline__end');
      const text = !end ? format(at, now) : end.classList.contains('timeline__end--last') ? ago(at, now) : day(at, now);
      if (time.textContent !== text) time.textContent = text;
    }
  }

  // The timeline writes its handle's date as the reader moves; each new date is written again here.
  new MutationObserver(records => {
    for (const record of records) if (record.target instanceof HTMLElement && record.target.matches('.timeline__date')) handle(record.target);
  }).observe(document.documentElement, { subtree: true, attributes: true, attributeFilter: ['data-at'] });

  function start() {
    write(document);
    for (const span of document.querySelectorAll('.timeline__date[data-at]')) handle(span);
    if (!timer && enabled()) timer = setInterval(() => write(document), MINUTE);
  }

  document.addEventListener('gonof:ready', start);
  document.addEventListener('gonof:swap', event => {
    const target = event.detail?.target;
    write(target instanceof Element && target !== document.body ? target : document);
    if (!timer && enabled()) timer = setInterval(() => write(document), MINUTE);
  });
  if (document.readyState !== 'loading') start();
})();
