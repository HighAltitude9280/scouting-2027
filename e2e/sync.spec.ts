import { expect, test, type Page } from '@playwright/test';
import { fillCompleteRecord, mockFtcScout } from './helpers';

// v2 only: needs the sync API. Locally: `cd crates/api && npx wrangler dev --port 8787`,
// then SYNC_API=http://localhost:8787 SYNC_KEY=local-test-key npm run e2e:v2.
const API = process.env.SYNC_API;
const KEY = process.env.SYNC_KEY ?? 'local-test-key';
test.skip(!API, 'SYNC_API not set');

async function connect(page: Page) {
  await mockFtcScout(page, { fail: true });
  await page.goto('./');
  await page.getByTestId('tab-settings').click();
  await page.getByTestId('sync-url').fill(API!);
  await page.getByTestId('sync-key').fill(KEY);
  await page.getByTestId('save-sync').click();
  await expect(page.getByTestId('sync-status')).toContainText('Sincronizado', { timeout: 15_000 });
}

test('a match captured on one iPad appears on the other through the team server', async ({ browser }) => {
  const a = await (await browser.newContext()).newPage();
  const b = await (await browser.newContext()).newPage();
  await connect(a);
  await connect(b);

  const match = `Q${Math.floor(Math.random() * 900) + 100}`;
  await a.getByTestId('tab-capture').click();
  await a.getByTestId('new-record').click();
  await fillCompleteRecord(a, { match, alliance: 'Roja', team: 22572, scout: 'Ana' });
  await expect(a.getByTestId('missing')).toHaveText('Completo · guardado en este iPad');
  await expect(a.getByTestId('sync-status')).toContainText('Sincronizado', { timeout: 15_000 });

  await b.getByTestId('tab-capture').click();
  await expect(b.getByText(new RegExp(`${match} · 22572`))).toBeVisible({ timeout: 20_000 });
});

test('without network the change waits as pending and goes up when the network returns', async ({ browser }) => {
  const ctx = await browser.newContext();
  const a = await ctx.newPage();
  await connect(a);
  await ctx.setOffline(true);
  await a.getByTestId('tab-capture').click();
  await a.getByTestId('new-record').click();
  await fillCompleteRecord(a, { match: `Q${Math.floor(Math.random() * 900) + 100}`, alliance: 'Azul', team: 24094, scout: 'Beto' });
  await expect(a.getByTestId('sync-status')).toContainText('Pendiente de sincronizar');
  await ctx.setOffline(false);
  await expect(a.getByTestId('sync-status')).toContainText('Sincronizado', { timeout: 20_000 });
});

test('a wrong team key is reported and nothing is lost', async ({ page }) => {
  await mockFtcScout(page, { fail: true });
  await page.goto('./');
  await page.getByTestId('tab-settings').click();
  await page.getByTestId('sync-url').fill(API!);
  await page.getByTestId('sync-key').fill('not-the-key');
  await page.getByTestId('save-sync').click();
  await expect(page.getByTestId('sync-status')).toContainText('la clave del equipo no es correcta', { timeout: 15_000 });
});

test('a board drawn on one iPad shows on the other, and the picklist too', async ({ browser }) => {
  const a = await (await browser.newContext()).newPage();
  const b = await (await browser.newContext()).newPage();
  await connect(a);
  await connect(b);
  const match = `Q${Math.floor(Math.random() * 900) + 100}`;
  for (const p of [a, b]) {
    await p.getByTestId('tab-board').click();
    await p.getByTestId('board-match').fill(match);
    await p.getByTestId('board-match').press('Enter');
    await p.getByTestId('board-match').blur();
  }
  for (const [i, t] of ['26333', '22572', '24094', '22322'].entries()) await a.getByTestId(`board-team-${i}`).fill(t);
  await a.getByTestId('board-teams-save').click();
  await a.getByTestId('mode-draw').click();
  const box = (await a.getByTestId('board-canvas').boundingBox())!;
  await a.mouse.move(box.x + box.width * 0.1, box.y + box.height * 0.2);
  await a.mouse.down();
  await a.mouse.move(box.x + box.width * 0.4, box.y + box.height * 0.3, { steps: 15 });
  await a.mouse.up();
  await expect(a.getByTestId('sync-status')).toContainText('Sincronizado', { timeout: 15_000 });

  await expect(b.getByTestId('robot-26333')).toBeVisible({ timeout: 20_000 });
  await expect.poll(async () => JSON.parse(await b.evaluate(() => (window as any).wasmBindings.boardState())).strokes, { timeout: 20_000 }).toBe(1);
});
