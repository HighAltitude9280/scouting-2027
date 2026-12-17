import { expect, test, type Page } from '@playwright/test';
import { mockFtcScout } from './helpers';

// v2 only (the TS app has no board).

type BoardState = { robots: Record<string, [number, number]>; paths: number; strokes: number; redUp: boolean; blueUp: boolean };

async function state(page: Page): Promise<BoardState> {
  return JSON.parse(await page.evaluate(() => (window as any).wasmBindings.boardState()));
}

/** Field point (0..1) to page pixels on the canvas. */
async function at(page: Page, x: number, y: number) {
  const box = (await page.getByTestId('board-canvas').boundingBox())!;
  return { x: box.x + x * box.width, y: box.y + y * box.height };
}

async function drag(page: Page, from: [number, number], to: [number, number], steps = 20) {
  const a = await at(page, ...from);
  const b = await at(page, ...to);
  await page.mouse.move(a.x, a.y);
  await page.mouse.down();
  await page.mouse.move(b.x, b.y, { steps });
  await page.mouse.up();
}

async function openBoard(page: Page, match = 'Q7') {
  await mockFtcScout(page, { fail: true });
  await page.goto('./');
  await page.getByTestId('tab-board').click();
  await page.getByTestId('board-match').fill(match);
  await page.getByTestId('board-match').press('Enter');
  await page.getByTestId('board-match').blur();
}

test('board: set the teams, place a robot, trace its AUTO path, undo, redo, and it survives a reload', async ({ page }) => {
  await openBoard(page);
  // MXTOQ has no published schedule: the teams are typed once.
  for (const [i, t] of ['26333', '22572', '24094', '22322'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
  await page.getByTestId('board-teams-save').click();
  await expect(page.getByTestId('robot-26333')).toBeVisible();
  await expect(page.getByTestId('card-24094')).toContainText('OPR');
  await expect(page.getByTestId('board-tentative')).toContainText('54.2'); // 27.6 + 26.6 season OPR

  await page.getByTestId('robot-26333').click();
  const p = await at(page, 0.25, 0.85);
  await page.mouse.click(p.x, p.y);
  await expect.poll(async () => Object.keys((await state(page)).robots)).toEqual(['26333']);

  await page.getByTestId('mode-trace').click();
  await drag(page, [0.25, 0.85], [0.45, 0.25]);
  await expect.poll(async () => (await state(page)).paths).toBe(1);
  expect((await state(page)).robots['26333'][1]).toBeLessThan(0.3);

  await page.getByTestId('board-undo').click();
  await expect.poll(async () => (await state(page)).paths).toBe(0);
  expect((await state(page)).robots['26333'][1]).toBeGreaterThan(0.8);
  await page.getByTestId('board-redo').click();
  await expect.poll(async () => (await state(page)).paths).toBe(1);

  // Each phase is its own board.
  await page.getByTestId('board-phase-teleop').click();
  await expect.poll(async () => Object.keys((await state(page)).robots)).toEqual([]);
  await page.getByTestId('board-phase-auto').click();

  await expect(page.getByTestId('board-saved')).toHaveText('Guardado en este dispositivo');
  await page.reload();
  await page.getByTestId('tab-board').click();
  await page.getByTestId('board-match').fill('Q7');
  await page.getByTestId('board-match').press('Enter');
  await page.getByTestId('board-match').blur();
  await expect.poll(async () => (await state(page)).paths).toBe(1);
  await expect(page.getByTestId('robot-26333')).toBeVisible();
});

test('board: free drawing, the CELL switch, erase and tray', async ({ page }) => {
  await openBoard(page, 'Q9');
  for (const [i, t] of ['26333', '22572', '24094', '22322'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
  await page.getByTestId('board-teams-save').click();
  await page.getByTestId('robot-24094').click();
  const p = await at(page, 0.8, 0.15);
  await page.mouse.click(p.x, p.y);

  await page.getByTestId('mode-draw').click();
  await drag(page, [0.1, 0.4], [0.3, 0.2]);
  await expect.poll(async () => (await state(page)).strokes).toBe(1);

  // Tap the blue ABAJO box: the blue CELL goes down.
  const cell = await at(page, 0.59, 0.4);
  await page.mouse.click(cell.x, cell.y);
  await expect.poll(async () => (await state(page)).blueUp).toBe(false);

  await page.getByTestId('board-erase').click();
  await expect.poll(async () => (await state(page)).strokes).toBe(0);
  await page.getByTestId('robot-24094').click();
  await page.getByTestId('board-tray').click();
  await expect.poll(async () => Object.keys((await state(page)).robots)).toEqual([]);
});

test('board: tracing stays within a 60 fps frame budget (Chromium, guide only)', async ({ page }) => {
  await openBoard(page, 'Q11');
  for (const [i, t] of ['26333', '22572', '24094', '22322'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
  await page.getByTestId('board-teams-save').click();
  await page.getByTestId('mode-draw').click();
  // Ten long strokes first, so the frame has real content to redraw.
  for (let i = 0; i < 10; i++) await drag(page, [0.05, 0.05 + i * 0.09], [0.95, 0.1 + i * 0.09], 40);
  await page.evaluate(() => {
    (window as any).__raf = [];
    const loop = (t: number) => { (window as any).__raf.push(t); if ((window as any).__raf.length < 400) requestAnimationFrame(loop); };
    requestAnimationFrame(loop);
  });
  const before = (await page.evaluate(() => (window as any).wasmBindings.boardFrames())).length;
  await drag(page, [0.1, 0.9], [0.9, 0.5], 120);
  const draws: number[] = (await page.evaluate(() => (window as any).wasmBindings.boardFrames())).slice(before);
  const raf: number[] = await page.evaluate(() => (window as any).__raf);
  const p95 = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length * 0.95)];
  const gaps = raf.slice(1).map((t, i) => t - raf[i]);
  console.log(`draws=${draws.length} draw p95=${p95(draws).toFixed(2)} ms, rAF gap p95=${p95(gaps).toFixed(2)} ms`);
  expect(draws.length).toBeGreaterThan(100);
  expect(p95(draws)).toBeLessThan(8); // half of a 16.7 ms frame
  expect(p95(gaps)).toBeLessThan(20);
});

test('picklist: starts by season OPR, reorders, tags and marks picked, and keeps it after reload', async ({ page }) => {
  await mockFtcScout(page, { fail: true });
  await page.goto('./');
  await page.getByTestId('tab-picklist').click();
  const rows = page.locator('.pick-row');
  await expect(rows.first()).toContainText('24094'); // best season OPR in the snapshot
  await page.getByTestId('pick-up-26333').click();
  await expect(rows.first()).toContainText('26333');
  await page.getByTestId('pick-tag-22572').selectOption('EVITAR');
  await page.getByTestId('pick-picked-24094').click();
  await expect(page.getByTestId('pick-24094')).toHaveClass(/picked/);
  await expect(page.getByTestId('picklist-saved')).toHaveText('Guardado en este dispositivo');
  await page.reload();
  await page.getByTestId('tab-picklist').click();
  await expect(rows.first()).toContainText('26333');
  await expect(page.getByTestId('pick-tag-22572')).toHaveValue('EVITAR');
  await expect(page.getByTestId('pick-24094')).toHaveClass(/picked/);
});

test('the speed panel in Ajustes reports open time, taps and board frames', async ({ page }) => {
  await openBoard(page, 'Q13');
  for (const [i, t] of ['26333', '22572', '24094', '22322'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
  await page.getByTestId('board-teams-save').click();
  await page.getByTestId('mode-draw').click();
  await drag(page, [0.1, 0.1], [0.9, 0.9], 60);
  for (const p of ['teleop', 'endgame', 'auto']) await page.getByTestId(`board-phase-${p}`).click();
  await page.getByTestId('tab-settings').click();
  await page.getByTestId('perf-refresh').click();
  const report = page.getByTestId('perf-report');
  await expect(report).toContainText('Abrir (meta < 1000 ms)');
  await expect(report).not.toContainText('Abrir (meta < 1000 ms): sin datos');
  await expect(report).toContainText(/Toque → pantalla, p95 de [1-9]\d* toques/);
  await expect(report).toContainText(/tiempo entre cuadros al trazar, p95 de [1-9]\d*/);
  console.log((await report.innerText()).replace(/\n+/g, ' | '));
});
