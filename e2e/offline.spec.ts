import { expect, test } from '@playwright/test';
import { fillCompleteRecord, mockFtcScout } from './helpers';

test('after one visit the app opens and captures with no network (airplane mode)', async ({ page, context }) => {
  await mockFtcScout(page, { fail: true });
  await page.goto('./');
  await expect(page.getByTestId('tab-capture')).toBeVisible();
  // Wait for the service worker to take control (precache done).
  await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
    if (!navigator.serviceWorker.controller) {
      await new Promise((r) => navigator.serviceWorker.addEventListener('controllerchange', r, { once: true }));
    }
  });

  await context.setOffline(true);
  await page.reload();
  await expect(page.getByTestId('net')).toHaveText('Sin red');
  await page.getByTestId('new-record').click();
  await fillCompleteRecord(page, { match: 'Q8', alliance: 'Azul', team: 24094, scout: 'Ana' });
  await expect(page.getByTestId('missing')).toHaveText('Completo · guardado en este iPad');

  await page.reload();
  await expect(page.getByTestId('record-item')).toContainText('Q8');
  // Team names still come from the cached snapshot.
  await page.getByTestId('tab-analysis').click();
  await expect(page.getByTestId('row-24094')).toContainText('Bellum');
  await expect(page.getByTestId('epa-24094')).toHaveText('20.5');
  await context.setOffline(false);
});
