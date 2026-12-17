import { readFileSync } from 'node:fs';
import type { Page } from '@playwright/test';

export const snapshot = JSON.parse(readFileSync(new URL('../public/snapshot/MXTOQ.json', import.meta.url), 'utf8'));

/** A published-looking MXTOQ schedule for tests (FTCScout has none yet). */
export function fakeMatches() {
  const m = (id: number, red: number[], blue: number[], played: boolean) => ({
    eventSeason: 2026, eventCode: 'MXTOQ', id, hasBeenPlayed: played, tournamentLevel: 'Quals', series: 0,
    scheduledStartTime: `2026-12-18T1${id}:00:00.000Z`,
    teams: [
      ...red.map((t, i) => ({ alliance: 'Red', station: i ? 'Two' : 'One', teamNumber: t })),
      ...blue.map((t, i) => ({ alliance: 'Blue', station: i ? 'Two' : 'One', teamNumber: t })),
    ],
    scores: null,
  });
  return [m(1, [26333, 8327], [24094, 22572], true), m(2, [22322, 31091], [26333, 25845], false)];
}

/** Routes FTCScout to deterministic data built from the snapshot. */
export async function mockFtcScout(page: Page, opts: { matches?: unknown[]; fail?: boolean } = {}) {
  await page.route('https://api.ftcscout.org/**', async (route) => {
    if (opts.fail) return route.abort();
    const path = new URL(route.request().url()).pathname.replace('/rest/v1/', '');
    const json = (body: unknown, status = 200) => route.fulfill({ status, contentType: 'application/json', body: JSON.stringify(body), headers: { 'access-control-allow-origin': '*' } });
    if (path === 'events/2026/MXTOQ') return json(snapshot.event);
    if (path === 'events/2026/MXTOQ/teams') return json(snapshot.teams.map((t: { teamNumber: number }) => ({ teamNumber: t.teamNumber, stats: null })));
    if (path === 'events/2026/MXTOQ/matches') return json(opts.matches ?? []);
    const qs = /^teams\/(\d+)\/quick-stats$/.exec(path);
    if (qs) {
      const t = snapshot.teams.find((x: { teamNumber: number }) => x.teamNumber === Number(qs[1]));
      return t?.quickStats ? json(t.quickStats) : json({}, 404);
    }
    const tm = /^teams\/(\d+)$/.exec(path);
    if (tm) return json({ name: snapshot.teams.find((x: { teamNumber: number }) => x.teamNumber === Number(tm[1]))?.name ?? '' });
    return json({}, 404);
  });
}

/** Fills a complete match record in the open editor. */
export async function fillCompleteRecord(page: Page, o: { match: string; alliance: 'Roja' | 'Azul'; team: number; scout: string }) {
  await page.getByTestId('f-match_label').fill(o.match);
  await page.getByTestId('f-alliance').getByRole('button', { name: o.alliance }).click();
  await page.getByTestId('f-team_number').fill(String(o.team));
  await page.getByTestId('f-scout_name').fill(o.scout);
  await page.getByTestId('phase-auto').click();
  await page.getByRole('button', { name: 'Casilla C2' }).click();
  await page.getByTestId('f-auto_leave').getByRole('button', { name: 'Sí' }).click();
  await page.getByTestId('shot-auto-pollen').click();
  await page.getByTestId('shot-auto-miss').click();
  await page.getByTestId('phase-teleop').click();
  for (let i = 0; i < 4; i++) await page.getByTestId('shot-teleop-pollen').click();
  await page.getByTestId('phase-endgame').click();
  await page.getByTestId('f-end_park').getByRole('button', { name: 'Sí' }).click();
  await page.getByTestId('f-robot_status').getByRole('button', { name: '100 % operativo' }).click();
  await page.getByTestId('f-card').getByRole('button', { name: 'Ninguna' }).click();
  await page.getByTestId('f-driver_skill').getByRole('button', { name: '4' }).click();
}
