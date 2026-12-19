import { PNG } from 'pngjs';
import { expect, test } from '@playwright/test';
import { fakeMatches, fillCompleteRecord, mockFtcScout } from './helpers';

function photo(): Buffer {
  const png = new PNG({ width: 64, height: 48 });
  png.data.fill(200);
  return PNG.sync.write(png);
}

test('pit record with a photo is saved per team and marked in the list', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await page.getByTestId('tab-pit').click();
  await page.getByTestId('pit-teams').getByRole('button', { name: /24094/ }).click();
  await page.getByTestId('f-drivetrain').getByRole('button', { name: 'Mecanum' }).click();
  await page.getByTestId('f-hive_mechanism').getByRole('button', { name: 'Shooter' }).click();
  await page.getByTestId('f-sensors').getByRole('button', { name: 'AprilTags (cámara)' }).click();
  await page.getByTestId('pit-photo').setInputFiles({ name: 'robot.png', mimeType: 'image/png', buffer: photo() });
  await expect(page.getByTestId('pit-thumbs').locator('img')).toHaveCount(1);
  await page.getByTestId('pit-close').click();
  await page.reload();
  await page.getByTestId('tab-pit').click();
  await expect(page.getByTestId('pit-teams').getByRole('button', { name: /24094/ })).toContainText('Con pit');
  await page.getByTestId('pit-teams').getByRole('button', { name: /24094/ }).click();
  await expect(page.getByTestId('f-drivetrain').getByRole('button', { name: 'Mecanum' })).toHaveAttribute('aria-pressed', 'true');
  await expect(page.getByTestId('pit-thumbs').locator('img')).toHaveCount(1);
});

test('analysis shows season OPR for all 19 teams and our next match with scouting of each robot', async ({ page }) => {
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q1', alliance: 'Roja', team: 22322, scout: 'Ana' });
  await page.getByTestId('close-editor').click();
  await page.getByTestId('tab-analysis').click();
  await expect(page.getByTestId('summary').locator('tbody tr')).toHaveCount(19);
  await expect(page.getByTestId('row-24094')).toContainText('40.8');
  await expect(page.getByTestId('row-26333')).toHaveClass(/us/);
  await expect(page.getByTestId('epa-22322')).toHaveText('20.5');
  const next = page.getByTestId('next-match');
  await expect(next).toContainText('Q2');
  await expect(next).toContainText('Aliado 25845');
  await expect(next).toContainText('Rival 22322');
  await expect(next).toContainText('Inicio AUTO: C2');
});

test('a pit record gets its own QR, without the photos', async ({ page }) => {
  await mockFtcScout(page);
  await page.goto('./');
  await page.getByTestId('tab-transfer').click();
  await expect(page.getByTestId('pit-qr-empty')).toBeVisible();
  await page.getByTestId('tab-pit').click();
  await page.getByTestId('pit-teams').getByRole('button', { name: /24094/ }).click();
  await page.getByTestId('f-drivetrain').getByRole('button', { name: 'Mecanum' }).click();
  await page.getByTestId('pit-photo').setInputFiles({ name: 'robot.png', mimeType: 'image/png', buffer: photo() });
  await expect(page.getByTestId('pit-thumbs').locator('img')).toHaveCount(1);
  await page.getByTestId('pit-close').click();
  await page.getByTestId('tab-transfer').click();
  await page.getByTestId('show-pit-qr').click();
  const payload = (await page.getByTestId('qr-image').getAttribute('data-payload')) ?? '';
  expect(payload).toMatch(/^HP1\|MXTOQ-24094\|1\|1\|/);
  expect(payload.length).toBeLessThanOrEqual(900);
});
