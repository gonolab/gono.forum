// The editor (apps/web/frontend/composer.js) on the development fixture: local drafts, toolbar and menus. Behavior, not
// layout, so one viewport is enough; the fixture's forums (`daily`, `showcase`) and thread 104 are fixed.
import { expect, test } from '@playwright/test';
import { instances } from './support/pages.js';

const ready = (page) => expect(page.locator('form[data-composer][data-composer-ready="true"]').first()).toBeAttached();
// Every local draft of this browser, as one string.
const drafts = (page) => page.evaluate(() => Object.keys(localStorage).filter((key) => key.includes(':draft:'))
  .map((key) => localStorage.getItem(key)).join('\n'));

for (const instance of instances().filter((instance) => instance.content === 'fixture')) {
  test.describe(`composer (${instance.language})`, () => {
    test.use({ storageState: instance.adminState });
    test.beforeEach(({}, testInfo) => {
      test.skip(testInfo.project.name !== 'desktop-light', 'behavior, not layout: one viewport is enough');
    });

    test.describe('drafts', () => {
      test('an untouched new-thread page saves no draft over the next forum', async ({ page }) => {
        const forum = page.locator('select[name="fid"] option:checked');
        await page.goto(`${instance.origin}/new/daily`);
        await ready(page);
        await expect(forum).toHaveText('Daily');
        await page.goto(`${instance.origin}/new/showcase`);
        await ready(page);
        await expect(forum).toHaveText('Showcase');
        expect(await drafts(page)).toBe('');
      });

      test('a forum the page chose outranks the draft, which still fills an unchosen one', async ({ page }) => {
        const forum = page.locator('select[name="fid"] option:checked');
        const body = page.locator('textarea[name="body"]');
        await page.goto(`${instance.origin}/new/daily`);
        await ready(page);
        await body.fill('A draft started in Daily');
        await page.goto(`${instance.origin}/new/showcase`);
        await ready(page);
        await expect(body).toHaveValue('A draft started in Daily');
        await expect(forum).toHaveText('Showcase');
        await page.goto(`${instance.origin}/new`);
        await ready(page);
        await expect(body).toHaveValue('A draft started in Daily');
        await expect(forum).toHaveText('Daily');
      });

      test('a quoted reply gets its draft back after a refresh', async ({ page }) => {
        await page.goto(`${instance.origin}/thread-104`);
        const quote = await page.locator('a[href*="quote="]').first().getAttribute('href');
        await page.goto(new URL(quote, instance.origin).href);
        await ready(page);
        const body = page.locator('#reply-editor textarea[name="body"]');
        const prefilled = await body.inputValue();
        expect(prefilled).toContain('(post:');
        await body.fill(`${prefilled}My answer to the quote`);
        await expect.poll(() => drafts(page)).toContain('My answer to the quote');
        await page.reload();
        await ready(page);
        await expect(body).toHaveValue(`${prefilled}My answer to the quote`);
        // Leaving the restored, untouched page keeps the draft.
        await page.goto(`${instance.origin}/`);
        expect(await drafts(page)).toContain('My answer to the quote');
      });

      test('closing an untouched tab keeps the draft another tab saved', async ({ page, context }) => {
        // Opened at the reply box, which a skin with the docked-composer module (the default has it) then opens.
        const thread = `${instance.origin}/thread-104#reply-editor`;
        const body = (tab) => tab.locator('#reply-editor textarea[name="body"]');
        await page.goto(thread);
        await ready(page);
        const second = await context.newPage();
        await second.goto(thread);
        await ready(second);
        await body(page).fill('Typed in the first tab');
        await expect.poll(() => drafts(page)).toContain('Typed in the first tab');
        await second.close({ runBeforeUnload: true });
        const third = await context.newPage();
        await third.goto(thread);
        await ready(third);
        await expect(body(third)).toHaveValue('Typed in the first tab');
      });
    });

    test.describe('toolbar and menus', () => {
      test('the code button fences a selection with a longer fence than any inside it', async ({ page }) => {
        await page.goto(`${instance.origin}/new`);
        await ready(page);
        const body = page.locator('textarea[name="body"]');
        const source = '```\n## Literal heading\n```';
        await body.fill(source);
        await body.evaluate((field) => field.setSelectionRange(0, field.value.length));
        await page.locator('[data-editor-action="code"]').click();
        await expect(body).toHaveValue(`\n\`\`\`\`\n${source}\n\`\`\`\`\n`);
        await page.locator('[data-editor-action="preview"]').click();
        const preview = page.locator('[data-editor-preview]');
        await expect(preview.locator('pre')).toContainText('## Literal heading');
        await expect(preview.locator('h2')).toHaveCount(0);
      });

      test('Escape that closes a menu or full screen leaves the docked reply box open', async ({ page }) => {
        await page.goto(`${instance.origin}/thread-104`);
        await ready(page);
        // The default skin does not dock the reply box: turn the behavior module on for this page only.
        await page.evaluate(() => { document.documentElement.dataset.behaviors = 'docked-composer'; });
        await page.addScriptTag({ url: `${instance.origin}/static/js/behaviors/docked-composer.js` });
        const dock = page.locator('html');
        const toggle = page.locator('div[data-composer-dock] > button');
        await toggle.click();
        await expect(dock).toHaveAttribute('data-composer-dock', 'open');
        await expect(page.locator('#reply-editor textarea[name="body"]')).toBeFocused();
        const picker = page.locator('#reply-editor [data-editor-picker]');
        await page.locator('#reply-editor [data-editor-action="emoji"]').click();
        await expect(picker).toBeVisible();
        await page.keyboard.press('Escape');
        await expect(picker).toBeHidden();
        await expect(dock).toHaveAttribute('data-composer-dock', 'open');
        await page.locator('#reply-editor [data-editor-action="fullscreen"]').click();
        await expect(dock).toHaveClass(/has-write-fullscreen/);
        await page.keyboard.press('Escape');
        await expect(dock).not.toHaveClass(/has-write-fullscreen/);
        await expect(dock).toHaveAttribute('data-composer-dock', 'open');
        // With nothing of the editor's left open, Escape closes the box.
        await page.keyboard.press('Escape');
        await expect(dock).toHaveAttribute('data-composer-dock', 'closed');
        await expect(toggle).toBeFocused();
      });

      test('Enter right after changing the mention search inserts a member found for the new term', async ({ page }) => {
        const members = { camellia: '41', sprout: '42' };
        await page.route('**/api/mentions?*', async (route) => {
          const term = new URL(route.request().url()).searchParams.get('q').trim();
          const found = Object.entries(members).filter(([name]) => name.startsWith(term));
          await route.fulfill({
            contentType: 'text/html',
            body: `<ul>${found.map(([name, uid]) => `<li data-uid="${uid}" data-username="${name}">${name}</li>`).join('')}</ul>`,
          });
        });
        await page.goto(`${instance.origin}/new`);
        await ready(page);
        const body = page.locator('textarea[name="body"]');
        await body.click();
        await page.locator('[data-editor-action="mention"]').click();
        const search = page.locator('[data-mention-query]');
        await search.fill('camellia');
        await expect(page.locator('.mention-menu button')).toHaveText(['@camellia']);
        await search.fill('sprout');
        await search.press('Enter');
        await expect(body).toHaveValue('[@sprout](member:42) ');
      });

      test('the posting guide follows the forum select', async ({ page }) => {
        const guides = page.locator('[data-forum-guidance]:visible');
        await page.goto(`${instance.origin}/new/showcase`);
        await ready(page);
        await expect(guides).toHaveCount(1);
        await expect(guides.locator('h2')).toHaveText(/Showcase/);
        await page.locator('select[name="fid"]').selectOption({ label: 'Daily' });
        await expect(guides).toHaveCount(1);
        await expect(guides.locator('h2')).toHaveText(/Daily/);
        await page.locator('select[name="fid"]').selectOption('');
        await expect(guides).toHaveCount(0);
        await expect(page.locator('[data-forum-guidance-hint]')).toBeVisible();
      });
    });

    test.describe('attachments', () => {
      test('a paused check is no longer polled, keeps its explanation and offers no Retry', async ({ page }) => {
        // The status the server sends for a check whose retries ran out (editor/attachment.html) and for one that
        // retries by itself.
        const row = (aid, extra, detail) => `<div class="upload-item" data-attachment-id="${aid}" data-state="pending" data-scan-status="error"${extra} data-filename="${aid}.png" data-insert-markdown=""><span class="upload-item__status" data-upload-status data-media-message>Waiting for the file check…</span><p class="upload-item__detail" data-media-detail>${detail}</p></div>`;
        const answers = {
          777: row(777, ' data-check-paused', 'The check or storage failed several times; paused until an administrator schedules a retry'),
          778: row(778, '', 'The check or storage is temporarily unavailable; it will retry automatically'),
        };
        const polls = { 777: 0, 778: 0 };
        await page.route(/\/api\/media\/(777|778)$/, async (route) => {
          const aid = route.request().url().split('/').pop();
          polls[aid] += 1;
          await route.fulfill({ contentType: 'text/html', body: answers[aid] });
        });
        await page.goto(`${instance.origin}/new`);
        await ready(page);
        // A draft holding both images, as if the author had uploaded them earlier.
        await page.evaluate(() => {
          const form = document.querySelector('form[data-composer]');
          const key = `gonof:${encodeURIComponent('/')}:draft:${encodeURIComponent(form.dataset.uid)}:${encodeURIComponent(form.dataset.draft)}`;
          const attachments = ['777', '778'].map((aid) => ({ aid, name: `${aid}.png`, state: 'processing', markdown: '', bound: false, inserted: false, marker: null }));
          localStorage.setItem(key, JSON.stringify({ timestamp: Date.now(), body: '', title: '', fid: '', attachments, request_key: '' }));
        });
        await page.reload();
        await ready(page);
        const paused = page.locator('[data-attachments] [data-attachment-id="777"]');
        const retrying = page.locator('[data-attachments] [data-attachment-id="778"]');
        await expect(paused).toContainText('paused until an administrator schedules a retry');
        await expect(paused.locator('[data-editor-action="retry-attachment"]')).toBeHidden();
        await expect(paused.locator('[data-editor-action="cancel-attachment"]')).toBeVisible();
        // The other image is polled again after two seconds; the paused one is not.
        await expect.poll(() => polls[778], { timeout: 6000 }).toBeGreaterThan(1);
        expect(polls[777]).toBe(1);
        await expect(retrying).toContainText('it will retry automatically');
      });
    });

    test.describe('replies', () => {
      test('a reply that succeeds after an error goes back to the whole thread page', async ({ page }) => {
        const thread = `${instance.origin}/thread-105`;
        const title = page.locator('#thread-title');
        // Opened at the reply box, which a skin with the docked-composer module (the default has it) then opens.
        await page.goto(`${thread}#reply-editor`);
        await ready(page);
        const heading = await title.textContent();
        const body = page.locator('textarea[name="body"]');
        const submit = page.locator('form[data-composer] button[type="submit"]:not([formaction])');
        // The server refuses a reference to an attachment that does not exist; the editor page takes the thread's place.
        await body.fill('See ![missing](attachment:999999999)');
        await Promise.all([
          page.waitForResponse((answer) => answer.url().endsWith('/api/thread-105/comments') && answer.status() === 422),
          submit.click(),
        ]);
        await expect(page.locator('[data-error-message]')).toBeVisible();
        await expect(title).toHaveCount(0);
        await ready(page);
        await body.fill('A reply corrected on the editor page');
        await submit.click();
        await expect(title).toHaveText(heading);
        await expect(page.locator('#topic-replies .floor').filter({ hasText: 'A reply corrected on the editor page' })).toHaveCount(1);
        expect(new URL(page.url()).pathname).toBe('/thread-105');
      });
    });

    test.describe('without scripts', () => {
      test.use({ javaScriptEnabled: false });

      test('Enter in the title posts the thread, not the image upload', async ({ page }) => {
        await page.goto(`${instance.origin}/new/daily`);
        await page.locator('input[name="title"]').fill('Posted with Enter');
        await page.locator('textarea[name="body"]').fill('A body for the thread');
        // Only which address the form goes to matters: answer it here, so no thread is created.
        await page.route('**/*', (route) => (route.request().method() === 'POST'
          ? route.fulfill({ status: 204, body: '' }) : route.continue()));
        const posted = page.waitForRequest((request) => request.method() === 'POST');
        await page.locator('input[name="title"]').press('Enter');
        expect(new URL((await posted).url()).pathname).toBe('/new');
      });

      test('every forum\'s posting guide shows under its name', async ({ page }) => {
        await page.goto(`${instance.origin}/new/showcase`);
        const titles = page.locator('[data-forum-guidance]:visible h2');
        await expect(titles).toHaveCount(6);
        await expect(titles.filter({ hasText: 'Daily' })).toHaveCount(1);
        await expect(titles.filter({ hasText: 'Showcase' })).toHaveCount(1);
        await expect(page.locator('[data-forum-guidance-hint]')).toBeHidden();
      });
    });
  });
}
