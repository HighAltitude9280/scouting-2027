import { readFileSync } from 'node:fs';
import { expect, test } from '@playwright/test';
import { fillCompleteRecord, mockFtcScout } from './helpers';

test('a file exported on the scout iPad imports on the analyst iPad without loss or duplicates', async ({ browser }) => {
  const scout = await browser.newContext({ viewport: { width: 1180, height: 820 }, hasTouch: true, acceptDownloads: true });
  const analyst = await browser.newContext({ viewport: { width: 1180, height: 820 }, hasTouch: true });
  const a = await scout.newPage();
  const b = await analyst.newPage();
  await mockFtcScout(a);
  await mockFtcScout(b);

  await a.goto('./');
  for (const [match, team] of [['Q1', 26333], ['Q2', 22572]] as const) {
    await a.getByTestId('new-record').click();
    await fillCompleteRecord(a, { match, alliance: 'Roja', team, scout: 'Ana' });
    await a.getByTestId('close-editor').click();
  }
  await a.getByTestId('tab-transfer').click();
  await expect(a.getByTestId('unexported')).toContainText('2 registros sin exportar');
  const [download] = await Promise.all([a.waitForEvent('download'), a.getByTestId('export-file').click()]);
  const file = await download.path();
  await expect(a.getByTestId('unexported')).toContainText('Todo lo de este iPad ya se exportó');
  const bundle = JSON.parse(readFileSync(file, 'utf8'));
  expect(bundle.matches).toHaveLength(2);

  await b.goto('./');
  await b.getByTestId('tab-transfer').click();
  await b.getByTestId('import-file').setInputFiles({ name: 'scouting.json', mimeType: 'application/json', buffer: readFileSync(file) });
  await expect(b.getByTestId('transfer-message')).toContainText('Importados: 2 nuevos, 0 actualizados, 0 sin cambio');
  // Importing the same file again does not duplicate anything.
  await b.getByTestId('import-file').setInputFiles({ name: 'scouting2.json', mimeType: 'application/json', buffer: readFileSync(file) });
  await expect(b.getByTestId('transfer-message')).toContainText('Importados: 0 nuevos, 0 actualizados, 2 sin cambio');
  await b.getByTestId('tab-capture').click();
  await expect(b.getByTestId('record-item')).toHaveCount(2);

  // Same records on both devices, field by field.
  const dump = (p: typeof a) => p.evaluate(async () => {
    const req = indexedDB.open('scouting-2027');
    const db: IDBDatabase = await new Promise((r) => { req.onsuccess = () => r(req.result); });
    const all: unknown[] = await new Promise((r) => { const q = db.transaction('matches').objectStore('matches').getAll(); q.onsuccess = () => r(q.result); });
    return JSON.stringify(all.sort((x, y) => String((x as { record_id: string }).record_id).localeCompare((y as { record_id: string }).record_id)));
  });
  expect(await dump(b)).toEqual(await dump(a));
  await scout.close();
  await analyst.close();
});

test('the QR modal shows a code whose payload is one of ours', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q4', alliance: 'Azul', team: 31091, scout: 'Ana' });
  await page.getByTestId('close-editor').click();
  await page.getByTestId('tab-transfer').click();
  await page.getByTestId('show-qr').click();
  const img = page.getByTestId('qr-image');
  await expect(img).toBeVisible();
  expect(await img.getAttribute('data-payload')).toMatch(/^HA1\|[0-9a-f-]+\|1\|\d+\|/);
});

test('a long record splits into QR parts and "Siguiente" walks through them', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q13', alliance: 'Roja', team: 21803, scout: 'Mila' });
  let seed = 7;
  const words = Array.from({ length: 400 }, () => { seed = (seed * 48271) % 2147483647; return seed.toString(36); });
  await page.getByTestId('f-notes').fill(words.join(' '));
  await page.getByTestId('close-editor').click();
  await page.getByTestId('tab-transfer').click();
  await page.getByTestId('show-qr').click();
  const modal = page.getByTestId('qr-modal');
  await expect(modal.getByRole('heading')).toContainText('parte 1 de');
  const next = modal.getByRole('button', { name: 'Siguiente', exact: true });
  await expect(next).toBeEnabled();
  const first = await page.getByTestId('qr-image').getAttribute('data-payload');
  await next.click();
  await expect(modal.getByRole('heading')).toContainText('parte 2 de');
  expect(await page.getByTestId('qr-image').getAttribute('data-payload')).toMatch(/^HA1\|[0-9a-f-]+\|2\|\d+\|/);
  expect(await page.getByTestId('qr-image').getAttribute('data-payload')).not.toEqual(first);
});

test('an incomplete record still gets a QR and says what it lacks', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await page.getByTestId('tab-transfer').click();
  await expect(page.getByTestId('qr-empty')).toBeVisible();
  await page.getByTestId('tab-capture').click();
  await page.getByTestId('new-record').click();
  await page.getByTestId('f-match_label').fill('Q5');
  await page.getByTestId('f-team_number').fill('2694');
  await page.getByTestId('close-editor').click();
  await page.getByTestId('tab-transfer').click();
  await expect(page.getByTestId('qr-empty')).toHaveCount(0);
  await expect(page.getByTestId('qr-incomplete')).toContainText('Incompleto: falta');
  await page.getByTestId('show-qr').click();
  expect(await page.getByTestId('qr-image').getAttribute('data-payload')).toMatch(/^HA1\|[0-9a-f-]+\|1\|\d+\|/);
});

test('the paper template CSV imports as match records', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  const header = JSON.parse(readFileSync(new URL('../src/domain/esquema.json', import.meta.url), 'utf8')).match.map((f: { key: string }) => f.key);
  const row: Record<string, string> = Object.fromEntries(header.map((k: string) => [k, '']));
  Object.assign(row, { event_code: 'MXTOQ', match_label: 'Q9', alliance: 'blue', team_number: '22322', scout_name: 'Papel', auto_start_tile: 'B1', auto_leave: '1', robot_status: 'operational', card: 'none', driver_skill: '3', teleop_pollen_in_cell: '4' });
  const csv = header.join(',') + '\n' + header.map((k: string) => row[k]).join(',') + '\n';
  await page.getByTestId('tab-transfer').click();
  await page.getByTestId('import-file').setInputFiles({ name: 'plantilla.csv', mimeType: 'text/csv', buffer: Buffer.from(csv) });
  await expect(page.getByTestId('transfer-message')).toContainText('1 nuevos');
  await page.getByTestId('tab-analysis').click();
  await expect(page.getByTestId('epa-22322')).toHaveText('13.0');
});
