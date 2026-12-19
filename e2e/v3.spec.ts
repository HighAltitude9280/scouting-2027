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
  await page.getByTestId('board-match').fill(match);
  await page.getByTestId('board-match').press('Enter');
  await page.getByTestId('board-match').blur();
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

test('board match list offers every match, not only the one in the box, and cards show team names', async ({ page }) => {
  const { fakeMatches } = await import('./helpers');
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  await page.getByTestId('tab-board').click();
  const box = page.getByTestId('board-match');
  await expect(box).toHaveValue('Q2');
  // Focus empties the box so the datalist suggests every match; each option says who plays.
  await box.focus();
  await expect(box).toHaveValue('');
  await expect(page.locator('#board-matches option')).toHaveCount(2);
  await expect(page.locator('#board-matches option[value="Q2"]')).toHaveAttribute('label', /^★ .* · 22322 31091 vs 26333 25845$/);
  // Leaving without picking puts the match back.
  await box.blur();
  await expect(box).toHaveValue('Q2');
  await box.fill('Q1');
  await box.press('Enter');
  await box.blur();
  await expect(page.getByTestId('card-name-24094')).toHaveText('Bellum');
  await expect(page.getByTestId('card-name-8327')).toHaveText('Spartans');
});
