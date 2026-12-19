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
