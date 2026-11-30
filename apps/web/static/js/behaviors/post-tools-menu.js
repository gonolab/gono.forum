// The post-tools-menu behavior module (docs/skins.md, "Behavior modules"): each post's tools (edit, moderate, report,
// withdraw) sit in a disclosure the server writes open with its toggle hidden, so that without this module they are
// the row of links they always were. The module folds each disclosure and marks it data-enhanced; behaviors.css then
// shows its toggle and hangs the links under it as a menu. One menu is open at a time; a click outside it or Escape
// closes it, and Escape returns the focus to its toggle. Replies posted in place get the same treatment when they
// arrive. Without JavaScript the disclosures stay open and the tools are the row of links.
(() => {
  const module = window.gonofModule?.('post-tools-menu', { start: scope => fold(scope) });
  if (!module) return;
  const root = document.documentElement;
  const NAME = 'post-tools-menu';
  const enabled = module.enabled;
  const folded = () => document.querySelectorAll(`details.mod-tools__more[data-enhanced="${NAME}"]`);

  function fold(scope) {
    if (!enabled() || !scope.querySelectorAll) return;
    for (const menu of scope.querySelectorAll('details.mod-tools__more:not([data-enhanced])')) {
      menu.open = false;
      menu.dataset.enhanced = NAME;
      menu.addEventListener('toggle', () => {
        if (!menu.open) return;
        for (const other of folded()) if (other !== menu) other.open = false;
      });
    }
  }

  document.addEventListener('click', event => {
    for (const menu of folded()) if (menu.open && !menu.contains(event.target)) menu.open = false;
  });
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape' || event.defaultPrevented) return;
    const menu = event.target.closest?.(`details.mod-tools__more[open][data-enhanced="${NAME}"]`);
    if (!menu) return;
    menu.open = false;
    menu.querySelector(':scope > summary')?.focus();
  });
})();
