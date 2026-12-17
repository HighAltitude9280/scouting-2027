import { describe, expect, it } from 'vitest';
import { newMatchRecord } from './records';
import { nextMatchFor, teamSummaries } from './analysis';
import type { MatchRecord } from './types';
import type { EventData } from '../data/ftcscout';

let n = 0;
const rec = (team: number, extra: Partial<MatchRecord>): MatchRecord => ({
  ...newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => `r${n++}`, () => 0),
  match_label: `Q${n}`, alliance: 'red', team_number: team, auto_start_tile: 'C1', auto_leave: true,
  robot_status: 'operational', card: 'none', driver_skill: 3, ...extra,
});

const event: EventData = {
  code: 'MXTOQ', name: 'Toluca', fetchedAt: 't', source: 'snapshot',
  teams: [
    { teamNumber: 24094, name: 'Bellum', eventOpr: null, seasonOpr: { tot: 40.8, auto: 10, dc: 25, eg: 5.8, worldRank: 300 } },
    { teamNumber: 26333, name: 'Low Altitude', eventOpr: null, seasonOpr: { tot: 27.6, auto: 9, dc: 18.6, eg: 4.9, worldRank: 2593 } },
    { teamNumber: 8327, name: 'Spartans', eventOpr: null, seasonOpr: null },
  ],
  matches: [
    { label: 'Q1', level: 'Quals', order: 1, scheduledStartTime: '2026-12-18T15:00:00Z', played: true, red: [26333, 8327], blue: [24094, 22572], redScore: 50, blueScore: 60 },
    { label: 'Q5', level: 'Quals', order: 5, scheduledStartTime: '2026-12-18T16:00:00Z', played: false, red: [24094, 1], blue: [26333, 2], redScore: null, blueScore: null },
    { label: 'Q9', level: 'Quals', order: 9, scheduledStartTime: '2026-12-18T17:00:00Z', played: false, red: [26333, 3], blue: [4, 5], redScore: null, blueScore: null },
  ],
};

describe('teamSummaries', () => {
  it('lists every event team, with FTCScout numbers even when not scouted', () => {
    const rows = teamSummaries([], event);
    expect(rows.map((r) => r.teamNumber)).toEqual([24094, 26333, 8327]);
    expect(rows[2]).toMatchObject({ name: 'Spartans', scouted: 0, epa: null, seasonOpr: null });
  });

  it('adds scouted teams that are not in the event list', () => {
    expect(teamSummaries([rec(99999, {})], event).map((r) => r.teamNumber)).toContain(99999);
  });

  it('computes EPA mean, floor, ceiling, accuracy, median cycle and reliability', () => {
    const records = [
      rec(26333, { auto_leave: true, teleop_shots_attempted: 10, teleop_pollen_in_cell: 8, teleop_cycle_times_s: [20, 30] }), // 3 + 20 = 23
      rec(26333, { auto_leave: false, teleop_shots_attempted: 10, teleop_pollen_in_cell: 4, teleop_cycle_times_s: [25], robot_status: 'partial_failure' }), // 10
      rec(26333, { robot_status: 'no_show', auto_leave: null }), // 0
    ];
    const row = teamSummaries(records, event).find((r) => r.teamNumber === 26333)!;
    expect(row.scouted).toBe(3);
    expect(row.epa).toBeCloseTo(11, 5);
    expect(row.floor).toBe(0);
    expect(row.ceiling).toBe(23);
    expect(row.accuracy).toBeCloseTo(0.6, 5);
    expect(row.cycleMedian).toBe(25);
    expect(row.reliability).toBeCloseTo(1 / 3, 5);
  });

  it('ignores records from other events', () => {
    const r = { ...rec(24094, {}), event_code: 'MXGUQ' };
    expect(teamSummaries([r], event).find((x) => x.teamNumber === 24094)!.scouted).toBe(0);
  });

  it('accuracy is null when there were no attempts', () => {
    const row = teamSummaries([rec(8327, {})], event).find((r) => r.teamNumber === 8327)!;
    expect(row.accuracy).toBeNull();
  });
});

describe('nextMatchFor', () => {
  it('returns the first unplayed match of the team with partners and rivals', () => {
    expect(nextMatchFor(26333, event)).toMatchObject({ label: 'Q5', alliance: 'blue', partners: [2], rivals: [24094, 1] });
  });

  it('returns null when the schedule is empty', () => {
    expect(nextMatchFor(26333, { ...event, matches: [] })).toBeNull();
  });
});
