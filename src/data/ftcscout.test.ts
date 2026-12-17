import { describe, expect, it, vi } from 'vitest';
import { readFileSync } from 'node:fs';
import { fetchEvent, matchLabel, parseMatches, parseSnapshot } from './ftcscout';

const fixture = JSON.parse(readFileSync(new URL('../../tests/fixtures/mxguq.json', import.meta.url), 'utf8'));
const snapshot = JSON.parse(readFileSync(new URL('../../public/snapshot/MXTOQ.json', import.meta.url), 'utf8'));

describe('matchLabel', () => {
  it('quals are Q<id>, playoffs are P<series>', () => {
    expect(matchLabel({ tournamentLevel: 'Quals', id: 12, series: 0 })).toBe('Q12');
    expect(matchLabel({ tournamentLevel: 'DoubleElim', id: 24001, series: 4 })).toBe('P4');
  });
});

describe('parseMatches (real MXGUQ data)', () => {
  const matches = parseMatches(fixture.matches);
  it('keeps every match ordered, with both alliances', () => {
    expect(matches).toHaveLength(39);
    expect(matches[0]).toMatchObject({ label: 'Q1', played: true, red: [22372, 24883] });
    expect(matches[0].blue).toHaveLength(2);
    expect(matches.at(-1)!.label).toBe('P10');
  });
  it('carries the official score', () => {
    expect(matches[0]).toMatchObject({ redScore: 41 });
  });
});

describe('parseSnapshot (MXTOQ, fetched 16-dic)', () => {
  const ev = parseSnapshot(snapshot);
  it('has the 19 registered teams with names, 26333 included', () => {
    expect(ev.teams).toHaveLength(19);
    expect(ev.teams.find((t) => t.teamNumber === 26333)?.name).toBe('PrepaTec - Low Altitude Robotics');
    expect(ev.source).toBe('snapshot');
  });
  it('keeps season OPR where FTCScout has it and null where the team has not played', () => {
    expect(ev.teams.find((t) => t.teamNumber === 24094)?.seasonOpr?.tot).toBeCloseTo(40.8, 1);
    expect(ev.teams.find((t) => t.teamNumber === 8327)?.seasonOpr).toBeNull();
  });
});

describe('fetchEvent', () => {
  it('builds the event from the live API (teams, names, quick stats, matches)', async () => {
    const calls: string[] = [];
    const fake = vi.fn(async (url: string) => {
      calls.push(url);
      const path = url.replace('https://api.ftcscout.org/rest/v1/', '');
      const body =
        path === 'events/2026/MXGUQ' ? { code: 'MXGUQ', name: 'Regional Jalisco' } :
        path === 'events/2026/MXGUQ/teams' ? fixture.teams.slice(0, 2) :
        path === 'events/2026/MXGUQ/matches' ? fixture.matches.slice(0, 1) :
        path.startsWith('teams/') && path.includes('quick-stats') ? { tot: { value: 50, rank: 10 }, auto: { value: 10 }, dc: { value: 30 }, eg: { value: 10 } } :
        path.startsWith('teams/') ? { name: `Team ${path.split('/')[1]}` } : null;
      return { ok: body !== null, status: body ? 200 : 404, json: async () => body } as Response;
    });
    const ev = await fetchEvent('MXGUQ', 2026, fake as unknown as typeof fetch, () => 'now');
    expect(ev.source).toBe('live');
    expect(ev.name).toBe('Regional Jalisco');
    expect(ev.teams[0]).toMatchObject({ name: 'Team 13531', seasonOpr: { tot: 50, worldRank: 10 } });
    expect(ev.teams[0].eventOpr?.tot).toBeGreaterThan(0);
    expect(ev.matches).toHaveLength(1);
  });

  it('a team without season stats (404) gets seasonOpr null instead of failing', async () => {
    const fake = vi.fn(async (url: string) => {
      const path = url.replace('https://api.ftcscout.org/rest/v1/', '');
      const body = path === 'events/2026/X' ? { code: 'X', name: 'X' } : path === 'events/2026/X/teams' ? [{ teamNumber: 1, stats: null }] : path === 'events/2026/X/matches' ? [] : path === 'teams/1' ? { name: 'Uno' } : null;
      return { ok: body !== null, status: body ? 200 : 404, json: async () => body } as Response;
    });
    const ev = await fetchEvent('X', 2026, fake as unknown as typeof fetch, () => 'now');
    expect(ev.teams).toEqual([{ teamNumber: 1, name: 'Uno', eventOpr: null, seasonOpr: null }]);
  });
});
