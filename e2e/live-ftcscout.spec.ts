import { expect, test } from '@playwright/test';

// Hits the real FTCScout API from the browser (CORS). Skipped with OFFLINE_ONLY=1.
test.skip(!!process.env.OFFLINE_ONLY, 'live API test disabled');

test('the browser reads MXTOQ live from FTCScout (CORS) and finds 26333', async ({ page }) => {
  await page.goto('./');
  await page.getByTestId('tab-settings').click();
  await page.getByTestId('refresh-ftcscout').click();
  await expect(page.getByTestId('settings-message')).toContainText('FTCScout actualizado', { timeout: 30_000 });
  await expect(page.getByTestId('event-source')).toContainText('fuente: live');
  await page.getByTestId('tab-analysis').click();
  await expect(page.getByTestId('row-26333')).toContainText('PrepaTec - Low Altitude Robotics');
});
