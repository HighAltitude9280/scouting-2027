import { expect, test } from '@playwright/test';
import { fillCompleteRecord, mockFtcScout } from './helpers';

test.beforeEach(async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
});

test('a new record lists every missing required field and cannot advance', async ({ page }) => {
  await page.getByTestId('new-record').click();
  const missing = page.getByTestId('missing');
  await expect(missing).toContainText('Falta completar (9)');
  await expect(missing).toContainText('Match');
  await expect(missing).toContainText('Casilla de inicio');
  await expect(missing).toContainText('Habilidad del piloto (1–5)');
  await expect(page.getByTestId('next-record')).toBeDisabled();
});

test('captures a full match on an iPad in landscape, with points, and survives a reload', async ({ page }) => {
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q3', alliance: 'Roja', team: 26333, scout: 'Ana' });
  await expect(page.getByTestId('missing')).toHaveText('Completo · guardado en este iPad');
  // AUTO: LEAVE 3 + 1 ball 2.5; TELEOP: 4 balls 10; END: PARK 5.
  await expect(page.getByTestId('points')).toContainText('20.5 pts');
  await page.getByTestId('phase-teleop').click();
  await expect(page.getByTestId('shot-teleop-stats')).toContainText('Intentados 4');

  await page.reload();
  await expect(page.getByTestId('record-item')).toHaveCount(1);
  await expect(page.getByTestId('record-item')).toContainText('Q3');
  await expect(page.getByTestId('record-item')).toContainText('Completo');
  await expect(page.getByTestId('record-item')).toContainText('20.5 pts');
});

test('undo removes the last shot of the phase', async ({ page }) => {
  await page.getByTestId('new-record').click();
  await page.getByTestId('phase-teleop').click();
  await page.getByTestId('shot-teleop-pollen').click();
  await page.getByTestId('shot-teleop-miss').click();
  await expect(page.getByTestId('shot-teleop-stats')).toContainText('Intentados 2');
  await page.getByTestId('shot-teleop-undo').click();
  await expect(page.getByTestId('shot-teleop-stats')).toContainText('Intentados 1');
  await expect(page.getByTestId('shot-teleop-stats')).toContainText('Acierto 100 %');
});

test('a no-show only needs the header and the status', async ({ page }) => {
  await page.getByTestId('new-record').click();
  await page.getByTestId('f-match_label').fill('Q5');
  await page.getByTestId('f-alliance').getByRole('button', { name: 'Azul' }).click();
  await page.getByTestId('f-team_number').fill('8327');
  await page.getByTestId('f-scout_name').fill('Luis');
  await page.getByTestId('phase-endgame').click();
  await page.getByTestId('f-robot_status').getByRole('button', { name: 'No se presentó' }).click();
  await expect(page.getByTestId('missing')).toHaveText('Completo · guardado en este iPad');
});

test('with a published schedule, the team is picked from the alliance', async ({ page }) => {
  await page.unrouteAll();
  const { fakeMatches } = await import('./helpers');
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  await page.getByTestId('tab-settings').click();
  await page.getByTestId('refresh-ftcscout').click();
  await expect(page.getByTestId('settings-message')).toContainText('19 equipos, 2 matches');
  await page.getByTestId('tab-capture').click();
  await page.getByTestId('new-record').click();
  await page.getByTestId('f-match_label').fill('Q2');
  await page.getByTestId('f-alliance').getByRole('button', { name: 'Azul' }).click();
  await page.getByTestId('team-from-schedule').getByRole('button', { name: '25845' }).click();
  await expect(page.getByTestId('f-team_number')).toHaveValue('25845');
});
