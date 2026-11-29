// The built-in skins (docs/skins.md, "Built-in skins") with the behavior modules they turn on, on the development
// fixture. Each test previews its skin, which shows it to this browser context only, so other tests keep the site's
// skin. The fixture's thread 104 is fixed and the administrator may reply there.
import { expect, test } from '@playwright/test';
import { instances } from './support/pages.js';

/** Starts a preview of `skin` in the page's browser context (the preview cookie). */
async function preview(page, instance, skin) {
  const manage = await (await page.request.get(`${instance.origin}/manage/skins`)).text();
  const csrf = manage.match(/name="_csrf" value="([^"]+)"/)[1];
  const answer = await page.request.post(`${instance.origin}/manage/skins/preview`, {
    headers: { origin: instance.origin },
    form: { _csrf: csrf, choice: `${skin}:` },
    maxRedirects: 0,
  });
  expect(answer.status()).toBe(303);
}

for (const instance of instances().filter((instance) => instance.content === 'fixture')) {
  test.describe(`built-in skins (${instance.language})`, () => {
    test.use({ storageState: instance.adminState });

    for (const skin of ['atrium', 'harbor', 'ledger']) {
      test(`${skin}: the reply box docked open covers the page under it`, async ({ page }) => {
        await preview(page, instance, skin);
        await page.goto(`${instance.origin}/thread-104`);
        const html = page.locator('html');
        await expect(html).toHaveAttribute('data-skin', skin);
        await page.locator('div[data-composer-dock] > button').click();
        await expect(html).toHaveAttribute('data-composer-dock', 'open');
        const box = page.locator('#reply-editor');
        await expect(box).toBeVisible();
        // The skin's own look for the reply box at the end of the thread (no ground, no padding, a dashed outline)
        // must not reach the floating panel: it keeps an opaque ground, so the page text under it does not show.
        const look = await box.evaluate((element) => {
          const style = getComputedStyle(element);
          return { background: style.backgroundColor, position: style.position, padding: style.paddingInlineStart };
        });
        expect(look.position).toBe('fixed');
        expect(look.background, 'an opaque ground').toMatch(/^rgb\(/);
        expect(look.padding).toBe('16px');
        // What is drawn at the box's title is the box itself.
        const onTop = await page.locator('#reply-editor-title').evaluate((title) => {
          const area = title.getBoundingClientRect();
          const found = document.elementFromPoint(area.left + 4, area.top + area.height / 2);
          return title.closest('#reply-editor').contains(found);
        });
        expect(onTop).toBe(true);
      });
    }

    // Atrium turns on the post-tools-menu module: the server writes each post's tools open, the module folds them.
    test('atrium: a post\'s tools fold into a menu that Escape closes', async ({ page }) => {
      await preview(page, instance, 'atrium');
      await page.goto(`${instance.origin}/thread-104`);
      const menu = page.locator('details.mod-tools__more').first();
      await expect(menu).toHaveAttribute('data-enhanced', 'post-tools-menu');
      await expect(menu).toHaveJSProperty('open', false);
      const toggle = menu.locator(':scope > summary');
      const first = menu.locator('.mod-tools__link').first();
      await expect(first).toBeHidden();
      await toggle.click();
      await expect(first).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(first).toBeHidden();
      await expect(toggle).toBeFocused();
    });

    // Atrium's rail-expand module: a button at the foot of the start rail widens it to show the names, and the
    // choice holds on the next page.
    test('atrium: the start rail widens to show its names', async ({ page }) => {
      await page.setViewportSize({ width: 1440, height: 900 });
      await preview(page, instance, 'atrium');
      await page.goto(`${instance.origin}/`);
      const html = page.locator('html');
      const button = page.locator('[data-side-nav] > button.rail-expand');
      const label = page.locator('[data-side-nav] .block-site__label').first();
      await expect(button).toHaveAttribute('aria-expanded', 'false');
      await expect(label).toHaveCSS('position', 'absolute');
      await button.click();
      await expect(html).toHaveAttribute('data-rail-expanded', '');
      await expect(button).toHaveAttribute('aria-expanded', 'true');
      await expect(label).toHaveCSS('position', 'static');
      const width = await page.locator('[data-side-nav]').evaluate((rail) => rail.getBoundingClientRect().width);
      expect(width).toBe(200);
      // The choice is a cookie the server reads: it writes the width on the page itself, the sign-in page included.
      for (const path of ['/forums', '/login']) {
        const served = await (await page.request.get(`${instance.origin}${path}`)).text();
        expect(served.match(/<html\b[^>]*>/)[0], path).toContain(' data-rail-expanded');
      }
      await page.goto(`${instance.origin}/forums`);
      await expect(html).toHaveAttribute('data-rail-expanded', '');
      await page.locator('[data-side-nav] > button.rail-expand').click();
      await expect(html).not.toHaveAttribute('data-rail-expanded', '');
    });

    // Atrium's infinite-scroll module: nearing the page links adds the next page's rows, which the unread marks reach,
    // and the page links follow.
    test('atrium: the next page of a list arrives under the first', async ({ page }) => {
      await preview(page, instance, 'atrium');
      await page.goto(`${instance.origin}/?sort=created`);
      const title = await page.title();
      const rows = page.locator('ul[data-scroll-list] > li[data-thread-id]');
      const first = await rows.count();
      const pager = page.locator('.listing__main > .pager');
      test.skip(await pager.count() === 0, 'the list has one page');
      await pager.scrollIntoViewIfNeeded();
      await expect.poll(() => rows.count()).toBeGreaterThan(first);
      const ids = await rows.evaluateAll((items) => items.map((item) => item.dataset.threadId));
      expect(new Set(ids).size).toBe(ids.length);
      await expect(page.locator('.listing__main > .pager [aria-current="page"]')).toHaveText('2');
      await expect(page).toHaveTitle(title);
      expect(page.url()).toBe(`${instance.origin}/?sort=created`);
    });

    // Atrium's online-status module asks about the page's authors and marks the avatars of those online, and only
    // those.
    test('atrium: the avatars of online authors carry a dot', async ({ page }) => {
      await preview(page, instance, 'atrium');
      const asked = page.waitForResponse((response) => response.url().includes('/api/presence?uids='));
      await page.goto(`${instance.origin}/thread-104`);
      const answer = await (await asked).json();
      expect(Array.isArray(answer.online)).toBe(true);
      await page.waitForTimeout(100);
      const floors = await page.locator('article.thread .floor, #topic-replies .floor').evaluateAll((items) => items.map((floor) => ({
        uid: Number(floor.querySelector('.row-author[href]')?.getAttribute('href')?.match(/\/space\/(\d+)/)?.[1] || 0),
        online: floor.querySelector(':scope > .row-avatar')?.hasAttribute('data-online') || false,
        offline: floor.querySelector(':scope > .row-avatar')?.hasAttribute('data-offline') || false,
      })));
      expect(floors.length).toBeGreaterThan(0);
      // Online authors get the green dot, the others the grey one.
      for (const floor of floors.filter((floor) => floor.uid)) {
        expect(floor.online, `uid ${floor.uid}`).toBe(answer.online.includes(floor.uid));
        expect(floor.offline, `uid ${floor.uid}`).toBe(!answer.online.includes(floor.uid));
      }
    });

    // Atrium's list-menus module folds the toolbar's sort and category tabs into two menus; their links load as before.
    test('atrium: a list\'s sort and categories are menus', async ({ page }) => {
      await preview(page, instance, 'atrium');
      await page.goto(`${instance.origin}/`);
      const menus = page.locator('.list-toolbar details.list-menu[data-enhanced="list-menus"]');
      await expect(menus).toHaveCount(2);
      const sort = menus.first();
      const toggle = sort.locator(':scope > summary');
      const current = await sort.locator('.tabs__item[aria-current]').textContent();
      await expect(toggle).toHaveText(current.trim());
      const created = sort.locator('a.tabs__item[href*="sort=created"]');
      await expect(created).toBeHidden();
      await toggle.click();
      await expect(created).toBeVisible();
      // One menu open at a time.
      await menus.nth(1).locator(':scope > summary').click();
      await expect(sort).toHaveJSProperty('open', false);
      await page.keyboard.press('Escape');
      await expect(menus.nth(1)).toHaveJSProperty('open', false);
      await toggle.click();
      const label = (await created.textContent()).trim();
      await created.click();
      await expect(page).toHaveURL(/sort=created/);
      await expect(page.locator('.list-toolbar details.list-menu').first().locator(':scope > summary')).toHaveText(label);
    });

    // Atrium's inline-replies module opens a reply's nested replies under it in the flat view, and closes them.
    test('atrium: a reply\'s own replies open under it in the flat view', async ({ page }) => {
      await preview(page, instance, 'atrium');
      await page.goto(`${instance.origin}/thread-103?view=flat`);
      const link = page.locator('a.floor__replies[data-enhanced="inline-replies"]').first();
      await expect(link).toHaveAttribute('aria-expanded', 'false');
      await link.click();
      await expect(link).toHaveAttribute('aria-expanded', 'true');
      expect(page.url()).toContain('view=flat');
      const box = page.locator('.floor__inline-replies');
      await expect(box.locator('.floor').first()).toBeVisible();
      expect(await box.locator('[id]').count()).toBe(0);
      const ids = await page.locator('[id]').evaluateAll((items) => items.map((item) => item.id));
      expect(new Set(ids).size).toBe(ids.length);
      await link.click();
      await expect(link).toHaveAttribute('aria-expanded', 'false');
      await expect(box).toBeHidden();
    });

    // Harbor's hero-dismiss module closes the welcome, and the server leaves it out of later pages.
    test('harbor: a closed welcome stays closed', async ({ page }) => {
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/`);
      const intro = page.locator('.page-hero .site-intro[data-enhanced="hero-dismiss"]');
      await expect(intro).toBeVisible();
      await intro.locator('button.hero-dismiss').click();
      await expect(page.locator('.page-hero')).toHaveCount(0);
      await expect(page.locator('#main')).toBeFocused();
      await page.reload();
      await expect(page.locator('.site-intro')).toHaveCount(0);
      await expect(page.locator('html')).toHaveAttribute('data-skin', 'harbor');
    });

    // Harbor leaves the side column out of thread pages: the drawer holds the boards at every width, and the rest of
    // the page is inert while it is open.
    test('harbor: a thread page keeps the boards in the drawer', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/thread-104`);
      await expect(page.locator('html')).toHaveAttribute('data-side-folded', '');
      await expect(page.locator('[data-side-nav]')).toHaveCount(0);
      const toggle = page.locator('.mobile-nav > summary');
      await expect(toggle).toBeVisible();
      await toggle.click();
      await expect(page.locator('.mobile-nav .drawer')).toBeVisible();
      await expect(page.locator('#main')).toHaveJSProperty('inert', true);
      // The board pages keep the column.
      await page.goto(`${instance.origin}/`);
      await expect(page.locator('[data-side-nav]')).toBeVisible();
      await expect(page.locator('.mobile-nav > summary')).toBeHidden();
    });

    // Harbor's phone header shows the page's title with a search button and a new-thread button.
    test('harbor: the phone header names the page', async ({ page }) => {
      await page.setViewportSize({ width: 390, height: 844 });
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/thread-104`);
      const title = (await page.locator('#thread-title').textContent()).trim();
      await expect(page.locator('.masthead__title')).toBeVisible();
      await expect(page.locator('.masthead__title')).toHaveText(title);
      await expect(page.locator('.masthead__brand')).toBeHidden();
      await expect(page.locator('.masthead__compose')).toBeVisible();
      await expect(page.locator('.masthead__back')).toBeVisible();
      const find = page.locator('.masthead__inner > details.masthead__find');
      await expect(find).toBeVisible();
      await find.locator(':scope > summary').click();
      await expect(page.locator('#site-search-phone')).toBeFocused();
    });

    // Harbor's share module copies the thread's address where the browser has no share sheet.
    test('harbor: the share button copies the thread\'s address', async ({ page }) => {
      await page.addInitScript(() => {
        Object.defineProperty(navigator, 'share', { value: undefined, configurable: true });
        Object.defineProperty(navigator, 'clipboard', {
          value: { writeText: (text) => { window.gonofCopied = text; return Promise.resolve(); } },
          configurable: true,
        });
      });
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/thread-104?view=flat`);
      const button = page.locator('.block-reply .share__button');
      await expect(button).toBeVisible();
      await button.click();
      await expect(page.locator('.share__status')).not.toBeEmpty();
      const canonical = await page.locator('link[rel="canonical"]').getAttribute('href');
      expect(await page.evaluate(() => window.gonofCopied)).toBe(new URL(canonical, instance.origin).href);
      await expect(button).toBeFocused();
    });

    // Harbor's likers module names who liked a post for members, and follows a new like.
    test('harbor: members see who liked a post', async ({ page }) => {
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/thread-104`);
      const name = (await page.locator('[data-current-user]').textContent()).trim();
      // A post of someone else the administrator has not liked yet.
      const id = await page.locator('#topic-replies .floor').evaluateAll((floors, me) => {
        for (const item of floors) {
          const author = item.querySelector(':scope > .row-body .row-author')?.textContent.trim();
          const control = item.querySelector(':scope > .row-body > .actions-bar form.reaction-control');
          if (control && author && author !== me && control.querySelector('button[aria-pressed="false"]')) return control.id;
        }
        return null;
      }, name);
      expect(id).toBeTruthy();
      const form = page.locator(`#${id}`);
      const floor = page.locator(`.floor:has(> .row-body > .actions-bar #${id})`);
      const asked = page.waitForResponse((response) => response.url().includes('/api/likers?pids='));
      await form.locator('button').click();
      await asked;
      const line = floor.locator(':scope > .row-body > p.floor__likers');
      await expect(line).toBeVisible();
      await expect(line.locator('a', { hasText: name })).toHaveCount(1);
      // Undo the like: the line goes with the last like.
      const count = Number((await page.locator(`#${id} [data-reaction-count]`).textContent()).replace(/\D/g, ''));
      await page.locator(`#${id} button`).click();
      if (count === 1) await expect(line).toHaveCount(0);
      else await expect(line.locator('a', { hasText: name })).toHaveCount(0);
    });

    // Harbor's search-suggest module lists threads as the reader types; the keyboard opens one.
    test('harbor: the search field suggests threads', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/`);
      const field = page.locator('.masthead__inner > form input.masthead__query');
      await expect(field).toHaveAttribute('role', 'combobox');
      await field.fill('Rust');
      const list = page.locator(`#${await field.getAttribute('aria-controls')}`);
      await expect(list).toBeVisible();
      await expect(field).toHaveAttribute('aria-expanded', 'true');
      const first = list.locator('.search-suggest__option--thread').first();
      await expect(first).toBeVisible();
      const href = await first.getAttribute('data-href');
      await field.press('ArrowDown');
      await expect(field).toHaveAttribute('aria-activedescendant', await first.getAttribute('id'));
      await expect(first).toHaveAttribute('aria-selected', 'true');
      await field.press('Enter');
      await expect(page).toHaveURL(new URL(href, instance.origin).href);
    });

    // Harbor's notification-menu module opens the notifications in a panel; Escape closes it.
    test('harbor: the bell opens the notifications', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'harbor');
      await page.goto(`${instance.origin}/`);
      const bell = page.locator('button.notification-menu__toggle');
      await expect(bell).toBeVisible();
      await expect(page.locator('#notification-link')).toBeHidden();
      await bell.click();
      await expect(bell).toHaveAttribute('aria-expanded', 'true');
      await expect(page.locator('#notification-menu #notification-list')).toBeVisible();
      await expect(page.locator('#notification-menu a.notification-menu__all')).toHaveAttribute('href', /\/my\/notifications$/);
      await page.keyboard.press('Escape');
      await expect(page.locator('#notification-menu')).toBeHidden();
      await expect(bell).toBeFocused();
    });

    // Harbor names who replied to a post, shows each post's time as its link, and names the timeline's ends.
    test('harbor: a thread names its repliers and its timeline ends', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'harbor');
      const asked = page.waitForResponse((response) => response.url().includes('/api/repliers?pids='));
      await page.goto(`${instance.origin}/thread-103?view=flat`);
      await asked;
      const line = page.locator('p.floor__repliers').first();
      await expect(line).toBeVisible();
      await expect(line.locator('a').first()).toHaveAttribute('href', /\/posts\/\d+$/);
      const floor = page.locator('#topic-replies .floor').first();
      await expect(floor.locator('a.floor__time').first()).toBeVisible();
      await expect(floor.locator('a.floor__number').first()).toBeHidden();
      await expect(page.locator('.timeline__end--first .timeline__end-label')).toBeVisible();
      await expect(page.locator('.timeline__end--last .timeline__end-label')).toBeVisible();
    });

    // Under a skin without the module the tools are the row of links, and the toggle stays hidden.
    test('default: a post\'s tools stay a row of links', async ({ page }) => {
      await preview(page, instance, 'default');
      await page.goto(`${instance.origin}/thread-104`);
      const menu = page.locator('details.mod-tools__more').first();
      await expect(menu).toHaveJSProperty('open', true);
      await expect(menu.locator(':scope > summary')).toBeHidden();
      await expect(menu.locator('.mod-tools__link').first()).toBeVisible();
    });

    // Ledger's header-title module: once the thread's title has scrolled away the header shows it, and its link goes
    // back up to it.
    test('ledger: the header shows the thread\'s title once it scrolls away', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'ledger');
      await page.goto(`${instance.origin}/thread-103`);
      const html = page.locator('html');
      const link = page.locator('.header-title a.header-title__link');
      await expect(link).toBeHidden();
      await page.evaluate(() => window.scrollTo(0, 900));
      await expect(html).toHaveAttribute('data-header-title', '');
      await expect(link).toBeVisible();
      await expect(link).toHaveText((await page.locator('#thread-title').textContent()).trim());
      await expect(page.locator('.header-title .board-chip')).toBeVisible();
      await link.click();
      await expect(page.locator('#thread-title')).toBeFocused();
      await expect(html).not.toHaveAttribute('data-header-title', '');
    });

    // Ledger's side-sections module folds the board tree, and the server keeps it folded on the next page.
    test('ledger: the boards\' section folds and stays folded', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'ledger');
      await page.goto(`${instance.origin}/`);
      const toggle = page.locator('.side-nav button.side-section__toggle');
      const tree = page.locator('.side-nav .block-boards__tree');
      await expect(toggle).toHaveAttribute('aria-expanded', 'true');
      await expect(tree).toBeVisible();
      await toggle.click();
      await expect(toggle).toHaveAttribute('aria-expanded', 'false');
      await expect(tree).toBeHidden();
      await page.reload();
      await expect(tree).toBeHidden();
      await expect(page.locator('.side-nav .block-nav[data-folded]')).toHaveCount(1);
      await expect(toggle).toHaveAttribute('aria-expanded', 'false');
      await toggle.click();
      await expect(tree).toBeVisible();
    });

    // Ledger's quote-selection module quotes a selection in a post into the reply box.
    test('ledger: a selection in a post is quoted in the reply box', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'ledger');
      await page.goto(`${instance.origin}/thread-104`);
      const selected = await page.locator('#floor-1 .prose').evaluate((prose) => {
        const walker = document.createTreeWalker(prose, NodeFilter.SHOW_TEXT, { acceptNode: (node) => (node.textContent.trim().length > 6 ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT) });
        const node = walker.nextNode();
        const range = document.createRange();
        range.setStart(node, 0);
        range.setEnd(node, 6);
        getSelection().removeAllRanges();
        getSelection().addRange(range);
        return range.toString();
      });
      const button = page.locator('button.quote-selection');
      await expect(button).toBeVisible();
      await button.click();
      await expect(page.locator('html')).toHaveAttribute('data-composer-dock', 'open');
      const field = page.locator('#reply-editor textarea');
      await expect(field).toBeFocused();
      const value = await field.inputValue();
      expect(value).toMatch(/\]\(post:\d+\)\n> /);
      expect(value).toContain(`> ${selected.trim()}`);
      await expect(button).toHaveCount(0);
      await field.fill('');
    });

    // Ledger's shortcuts module: j and k move through the list, o opens the thread, ? lists the keys.
    test('ledger: keys move through a list and open a thread', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await preview(page, instance, 'ledger');
      await page.goto(`${instance.origin}/`);
      const rows = page.locator('.rows--topics > .rows__item[data-thread-id]');
      await page.keyboard.press('j');
      await expect(page.locator('[data-shortcut-selected]')).toHaveCount(1);
      const first = await page.locator('[data-shortcut-selected]').getAttribute('data-thread-id');
      await page.keyboard.press('j');
      const second = await page.locator('[data-shortcut-selected]').getAttribute('data-thread-id');
      expect(second).not.toBe(first);
      await page.keyboard.press('k');
      await expect(page.locator('[data-shortcut-selected]')).toHaveAttribute('data-thread-id', first);
      await page.keyboard.press('?');
      const help = page.locator('dialog.shortcuts-help');
      await expect(help).toBeVisible();
      await expect(help.locator('kbd').first()).toHaveText('j');
      await page.keyboard.press('Escape');
      await expect(help).toBeHidden();
      await expect(rows.first()).toBeVisible();
      await page.keyboard.press('o');
      await expect(page).toHaveURL(new RegExp(`/thread-${first}(\\?|$)`));
    });

    // Ledger's new-threads module: when the list's first page holds a thread the page does not show, a button above
    // the list says so and loads the list again.
    test('ledger: a list says when newer threads wait', async ({ page }) => {
      await page.setViewportSize({ width: 1280, height: 900 });
      await page.clock.install();
      await preview(page, instance, 'ledger');
      await page.goto(`${instance.origin}/`);
      const row = page.locator('.rows--topics > .rows__item[data-thread-id]:not(.rows__item--pinned)').first();
      const id = await row.getAttribute('data-thread-id');
      await row.evaluate((element) => element.remove());
      await page.clock.fastForward(61 * 1000);
      const button = page.locator('div.new-threads[role="status"] button.new-threads__button');
      await expect(button).toBeVisible();
      await expect(button).toContainText('1');
      await button.click();
      await expect(page.locator(`.rows--topics > .rows__item[data-thread-id="${id}"]`)).toHaveCount(1);
      await expect(button).toHaveCount(0);
    });

    // Ledger's floor-position module: on a phone a button shows the floor being read and opens the timeline.
    test('ledger: a phone shows the floor being read and opens the timeline', async ({ page }) => {
      await page.setViewportSize({ width: 375, height: 812 });
      await preview(page, instance, 'ledger');
      await page.goto(`${instance.origin}/thread-103`);
      const button = page.locator('button.floor-position');
      await expect(button).toBeVisible();
      await expect(button).toHaveText(/^\d+ \/ \d+$/);
      await button.click();
      await expect(button).toHaveAttribute('aria-expanded', 'true');
      const sheet = page.locator('#floor-position-sheet');
      await expect(sheet).toBeVisible();
      await expect(sheet.locator('.block--thread-outline')).toBeVisible();
      await page.keyboard.press('Escape');
      await expect(sheet).toBeHidden();
      await expect(button).toBeFocused();
      await expect(page.locator('.layout__aside > .block--thread-outline')).toHaveCount(1);
    });
  });
}
