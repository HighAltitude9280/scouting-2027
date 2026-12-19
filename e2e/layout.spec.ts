import { expect, test } from '@playwright/test';
import { fakeMatches, fillCompleteRecord, mockFtcScout } from './helpers';

// v2/v3 only: no screen scrolls sideways on a phone, an iPad or a laptop.
const sizes = [
  { name: 'celular', width: 390, height: 844 },
  { name: 'tablet', width: 1180, height: 820 },
  { name: 'compu', width: 1440, height: 900 },
];
const tabs = ['capture', 'board', 'pit', 'transfer', 'analysis', 'picklist', 'settings'];

for (const size of sizes) {
  test(`no screen overflows sideways at ${size.width}×${size.height} (${size.name})`, async ({ page }) => {
    await page.setViewportSize({ width: size.width, height: size.height });
    await mockFtcScout(page, { matches: fakeMatches() });
    await page.goto('./');
    const overflow = () => page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);
    for (const t of tabs) {
      await page.getByTestId(`tab-${t}`).click();
      await expect.poll(overflow, { message: `tab ${t}` }).toBeLessThanOrEqual(0);
    }
    await page.getByTestId('tab-capture').click();
    await page.getByTestId('new-record').click();
    await fillCompleteRecord(page, { match: 'Q1', alliance: 'Roja', team: 22322, scout: 'Ana' });
    for (const p of ['auto', 'teleop', 'endgame']) {
      await page.getByTestId(`phase-${p}`).click();
      await expect.poll(overflow, { message: `editor ${p}` }).toBeLessThanOrEqual(0);
    }
  });
}

test('every visible button on the iPad is at least 44 px tall (touch target)', async ({ page }) => {
  await mockFtcScout(page, { matches: fakeMatches() });
  await page.goto('./');
  const small = async () => page.evaluate(() => [...document.querySelectorAll('button')]
    .filter((b) => b.offsetParent !== null && !b.closest('.tile-grid'))
    .map((b) => ({ t: (b.textContent || b.getAttribute('aria-label') || '').trim().slice(0, 20), h: Math.round(b.getBoundingClientRect().height) }))
    .filter((x) => x.h < 44));
  for (const t of ['capture', 'board', 'pit', 'transfer', 'analysis', 'picklist', 'settings']) {
    await page.getByTestId(`tab-${t}`).click();
    expect(await small(), `tab ${t}`).toEqual([]);
  }
  await page.getByTestId('tab-capture').click();
  await page.getByTestId('new-record').click();
  expect(await small(), 'editor').toEqual([]);
});
