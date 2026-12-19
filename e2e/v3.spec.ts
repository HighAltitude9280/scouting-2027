import { expect, test } from '@playwright/test';
import { mockFtcScout } from './helpers';

// v2/v3 only (the TS app has none of this).

test('a "missing" chip opens the phase of the field and shows it', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await page.getByTestId('new-record').click();
  await expect(page.getByTestId('missing-chip')).toHaveCount(9);
  await page.getByTestId('missing-chip').filter({ hasText: 'Habilidad del piloto' }).click();
  await expect(page.getByTestId('phase-endgame')).toHaveClass(/on/);
  await expect(page.getByTestId('f-driver_skill')).toBeInViewport();
  await page.getByTestId('f-driver_skill').getByRole('button', { name: '4' }).click();
  await expect(page.getByTestId('missing-chip')).toHaveCount(8);
  await page.getByTestId('missing-chip').filter({ hasText: 'Casilla de inicio' }).click();
  await expect(page.getByTestId('phase-auto')).toHaveClass(/on/);
  await expect(page.getByTestId('f-auto_start_tile')).toBeInViewport();
});

test('the empty record list says what to do', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await expect(page.getByTestId('empty-records')).toContainText('Nuevo registro');
});

async function openOurMatch(page: import('@playwright/test').Page, match = 'Q7') {
  await page.getByTestId('tab-board').click();
  const box = page.getByTestId('board-match');
  // With our matches in the schedule the picker is a dropdown; without a schedule it is typed.
  if ((await box.evaluate((el) => el.tagName)) === 'SELECT') return box.selectOption(match).then(() => undefined);
  await box.fill(match);
  await box.press('Enter');
  await box.blur();
}

for (const vp of [{ width: 1180, height: 820 }, { width: 390, height: 844 }]) {
  test(`ally card at ${vp.width}px: change X, the park side and the CELL, reload, and it stays`, async ({ page }) => {
    await page.setViewportSize(vp);
    await mockFtcScout(page, { fail: true });
    await page.goto('./');
    await openOurMatch(page);
    // Not our match yet: no card.
    for (const [i, t] of ['26333', '22572', '24094', '22322'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
    await page.getByTestId('board-teams-save').click();
    await page.getByTestId('ally-card-open').click();
    const card = page.getByTestId('ally-card');
    await expect(card).toBeVisible();
    await expect(page.getByTestId('ally-for')).toHaveText('Para 22572 · Tlaztec');
    await expect(page.getByTestId('ally-ask')).toContainText('Haz tu TIP antes de los 20 s; si no, vete a estacionar y libera tu lado de tiro.');
    await page.getByTestId('ally-deadline-minus').click();
    await page.getByTestId('ally-deadline-minus').click();
    await page.getByTestId('ally-deadline-minus').click();
    await expect(page.getByTestId('ally-deadline')).toHaveText('18.5 s');
    await page.getByTestId('ally-park-abajo').click();
    await page.getByTestId('ally-cell-publico').click();
    await page.getByTestId('ally-route-playoffs').click();
    await expect(page.getByTestId('ally-park-text')).toHaveText('ABAJO de la LOADING ZONE');
    // Fits the phone: nothing scrolls sideways.
    expect(await page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth)).toBeLessThanOrEqual(0);
    await page.getByTestId('ally-card-close').click();
    await expect(card).toHaveCount(0);

    await page.reload();
    await openOurMatch(page);
    await page.getByTestId('ally-card-open').click();
    await expect(page.getByTestId('ally-deadline')).toHaveText('18.5 s');
    await expect(page.getByTestId('ally-park-text')).toHaveText('ABAJO de la LOADING ZONE');
    await expect(page.getByTestId('ally-cell-text')).toHaveText('CELL del público');
    await expect(page.getByTestId('ally-route-playoffs')).toHaveClass(/on/);
  });
}

test('the ally card button only shows in a match of ours', async ({ page }) => {
  await mockFtcScout(page, { fail: true });
  await page.goto('./');
  await openOurMatch(page, 'Q8');
  for (const [i, t] of ['22572', '8327', '24094', '22322'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
  await page.getByTestId('board-teams-save').click();
  await expect(page.getByTestId('robot-8327')).toBeVisible();
  await expect(page.getByTestId('ally-card-open')).toHaveCount(0);
});

test('analysis: tier chips, picklist tag, search, quick filter, sort, and no dash rows', async ({ page }) => {
  const { fakeMatches, fillCompleteRecord } = await import('./helpers');
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q1', alliance: 'Roja', team: 22322, scout: 'Ana' });
  await page.getByTestId('close-editor').click();
  await page.getByTestId('tab-picklist').click();
  await page.getByTestId('pick-tag-24094').selectOption('TOP');
  await expect(page.getByTestId('picklist-saved')).toHaveText('Guardado en este dispositivo');
  await page.getByTestId('tab-analysis').click();
  const rows = page.getByTestId('summary').locator('tbody tr');
  await expect(rows).toHaveCount(19);
  await expect(page.getByTestId('row-24094')).toContainText('S 40.8');
  await expect(page.getByTestId('row-24094')).toContainText('TOP');
  await expect(page.getByTestId('summary')).not.toContainText('—');
  await expect(page.getByTestId('row-8327')).toContainText('Sin scouting');
  await page.getByTestId('analysis-search').fill('bears');
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText('22322');
  await page.getByTestId('analysis-search').fill('');
  await page.getByRole('button', { name: 'Con scouting' }).click();
  await expect(rows).toHaveCount(1);
  await expect(page.getByTestId('analysis-count')).toHaveText('1/19');
  await page.getByRole('button', { name: 'Con scouting' }).click();
  await page.locator('th', { hasText: 'Mundial' }).click();
  await expect(rows.first()).toContainText('24094'); // best world rank (#1313)
});

test('board team cards show our scouting and no dashes', async ({ page }) => {
  const { fakeMatches, fillCompleteRecord } = await import('./helpers');
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q1', alliance: 'Roja', team: 22322, scout: 'Ana' });
  await page.getByTestId('close-editor').click();
  await openOurMatch(page, 'Q2');
  await expect(page.getByTestId('card-scout-22322')).toHaveText('Scouting: EPA 20.5 · acierto 83 % · 1 m');
  await expect(page.getByTestId('card-scout-31091')).toHaveText('Sin scouting todavía');
  await expect(page.locator('.robot-cards')).not.toContainText('—');
});

test('analysis "Abrir en el board" opens our next match on the board, with the ally card', async ({ page }) => {
  const { fakeMatches } = await import('./helpers');
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  await page.getByTestId('tab-analysis').click();
  await page.getByTestId('next-open-board').click();
  await expect(page.getByTestId('tab-board')).toHaveClass(/on/);
  await expect(page.getByTestId('board-match')).toHaveValue('Q2');
  await expect(page.getByTestId('ally-card-open')).toBeVisible();
});

test('board match picker: a dropdown of only our matches, "Otro partido…" to type any, and team names on the cards', async ({ page }) => {
  const { fakeMatches } = await import('./helpers');
  const m = fakeMatches();
  // A third match without 26333 must not be offered.
  const q3 = { ...structuredClone(m[1]), id: 3, scheduledStartTime: '2026-12-18T13:00:00.000Z', teams: m[1].teams.map((x: any) => ({ ...x, teamNumber: x.teamNumber === 26333 ? 23897 : x.teamNumber })) };
  await mockFtcScout(page, { matches: [...m, q3] });
  await page.goto('./');
  await page.getByTestId('tab-board').click();
  const pick = page.getByTestId('board-match');
  await expect(pick).toHaveJSProperty('tagName', 'SELECT');
  await expect(pick).toHaveValue('Q2'); // our next unplayed match
  const options = pick.locator('option');
  await expect(options).toHaveCount(3); // Q1, Q2 and "Otro partido…"; never Q3
  await expect(options.nth(0)).toHaveText(/^Q1 · .* · rojo · con 8327 vs 24094 22572 · jugado$/);
  await expect(options.nth(1)).toHaveText(/^Q2 · .* · azul · con 25845 vs 22322 31091$/);
  await expect(options.nth(2)).toHaveText('Otro partido…');
  await pick.selectOption('Q1');
  await expect(page.getByTestId('card-name-24094')).toHaveText('Bellum');
  await expect(page.getByTestId('card-name-8327')).toHaveText('Spartans');
  await expect(page.getByTestId('ally-card-open')).toBeVisible();
  // Any other match is typed, then back to the dropdown.
  await pick.selectOption('__other');
  const box = page.getByTestId('board-match');
  await expect(box).toHaveJSProperty('tagName', 'INPUT');
  await box.fill('P3');
  await box.press('Enter');
  await box.blur();
  await expect(page.getByTestId('board-team-0')).toBeVisible(); // not in the schedule: teams are typed
  await page.getByTestId('board-match-ours').click();
  await expect(page.getByTestId('board-match')).toHaveJSProperty('tagName', 'SELECT');
  await expect(page.getByTestId('board-match')).toHaveValue('P3'); // still on P3, shown at the top
  await page.getByTestId('board-match').selectOption('Q2');
  await expect(page.getByTestId('card-name-22322')).toHaveText('BearsRobotics');
});

test('board opened before FTCScout answers moves to our next match once the schedule arrives', async ({ page }) => {
  const { fakeMatches } = await import('./helpers');
  await mockFtcScout(page, { matches: fakeMatches() });
  // The schedule answers late, as on a slow venue network.
  await page.route('https://api.ftcscout.org/rest/v1/events/2026/MXTOQ/matches', async (route) => {
    await new Promise((r) => setTimeout(r, 2500));
    await route.fulfill({ status: 200, contentType: 'application/json', body: JSON.stringify(fakeMatches()), headers: { 'access-control-allow-origin': '*' } });
  });
  await page.goto('./');
  await page.getByTestId('tab-board').click();
  await expect(page.getByTestId('board-match')).toHaveValue('Q2', { timeout: 10_000 });
  await expect(page.getByTestId('board-match')).toHaveJSProperty('tagName', 'SELECT');
});
