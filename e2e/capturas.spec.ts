import { mkdirSync } from 'node:fs';
import { test, type Page } from '@playwright/test';
import { fakeMatches, fillCompleteRecord, mockFtcScout } from './helpers';

// Screenshots of every main screen in 3 sizes, for before/after comparison.
// Not a test: runs only with CAPTURAS=<folder under docs/capturas>, e.g.
//   CAPTURAS=v3-antes npx playwright test --config playwright.v2.config.ts capturas
const dir = process.env.CAPTURAS;
const sizes = [
  { name: 'tablet', width: 1180, height: 820 },
  { name: 'celular', width: 390, height: 844 },
  { name: 'compu', width: 1440, height: 900 },
];

test.skip(!dir, 'only with CAPTURAS set');

for (const size of sizes) {
  test(`capturas ${size.name}`, async ({ page }) => {
    test.setTimeout(120_000);
    const out = `docs/capturas/${dir}`;
    mkdirSync(out, { recursive: true });
    // Phones: what the screen shows (fixed bars break full-page shots); larger: the whole page.
    const shot = (name: string, fullPage = size.name !== 'celular') =>
      page.screenshot({ path: `${out}/${size.name}-${name}.png`, fullPage, animations: 'disabled' });
    await page.setViewportSize({ width: size.width, height: size.height });
    await mockFtcScout(page, { matches: fakeMatches() });
    await page.goto('./');
    await page.getByTestId('tab-capture').click();
    await shot('captura-vacia');

    await page.getByTestId('new-record').click();
    await shot('captura-nueva', false);
    await fillCompleteRecord(page, { match: 'Q1', alliance: 'Roja', team: 22322, scout: 'Ana' });
    await page.getByTestId('phase-teleop').click();
    await shot('captura-llena', false);
    await page.getByTestId('close-editor').click();
    await shot('captura-lista');

    await page.getByTestId('tab-board').click();
    await openMatch(page);
    await shot('board', false);
    if (await page.getByTestId('ally-card-open').count()) {
      await page.getByTestId('ally-card-open').click();
      await shot('tarjeta-aliado', false);
      if (size.name === 'celular') {
        // The card is a fixed sheet: grow the screen to its height to see all of it.
        const h = await page.locator('.ally-card').evaluate((e) => Math.ceil(e.getBoundingClientRect().height));
        await page.setViewportSize({ width: size.width, height: Math.max(size.height, h) });
        await shot('tarjeta-aliado-completa', false);
        await page.setViewportSize({ width: size.width, height: size.height });
      }
      await page.getByTestId('ally-card-close').click();
    }

    await page.getByTestId('tab-pit').click();
    await shot('pit');
    await page.getByTestId('pit-teams').getByRole('button', { name: /24094/ }).click();
    await shot('pit-editor', false);
    await page.getByTestId('pit-close').click();
    await page.getByTestId('tab-transfer').click();
    await shot('pasar-datos');
    await page.getByTestId('tab-analysis').click();
    await page.getByTestId('summary').waitFor();
    await shot('analisis');
    await page.getByTestId('tab-picklist').click();
    await page.locator('.pick-row').first().waitFor();
    await shot('picklist');
    await page.getByTestId('tab-settings').click();
    await shot('ajustes');
  });
}

async function openMatch(page: Page) {
  const box = page.getByTestId('board-match');
  if ((await box.evaluate((el) => el.tagName)) === 'SELECT') await box.selectOption('Q2');
  else {
    await box.fill('Q2');
    await box.press('Enter');
    await box.blur();
  }
  const first = page.getByTestId('board-team-0');
  if (await first.isVisible().catch(() => false)) {
    for (const [i, t] of ['22322', '31091', '26333', '25845'].entries()) await page.getByTestId(`board-team-${i}`).fill(t);
    await page.getByTestId('board-teams-save').click();
  }
  await page.getByTestId('robot-26333').waitFor();
}
