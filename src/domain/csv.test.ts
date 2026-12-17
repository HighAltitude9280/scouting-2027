import { describe, expect, it } from 'vitest';
import schema from './esquema.json';
import { newMatchRecord } from './records';
import { matchesFromCsv, matchesToCsv, pitsToCsv } from './csv';
import type { MatchRecord } from './types';

const rec = (): MatchRecord => ({
  ...newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana, "la de pit"' }, () => 'r1', () => 0),
  match_label: 'Q7', alliance: 'red', team_number: 24094, auto_start_tile: 'B1', auto_leave: true,
  teleop_pollen_in_cell: 6, teleop_tip_ball_counts: [8, 9], teleop_cycle_times_s: [21.5, 19],
  end_flower_owned: 'unknown', robot_status: 'partial_failure', card: 'yellow', driver_skill: 4,
  notes: 'línea 1\nlínea 2',
});

describe('CSV', () => {
  it('uses exactly the schema keys as header (same as the paper template)', () => {
    const header = matchesToCsv([]).split('\r\n')[0];
    expect(header).toBe(schema.match.map((f) => f.key).join(','));
    expect(pitsToCsv([]).split('\r\n')[0]).toBe(schema.pit.map((f) => f.key).join(','));
  });

  it('round-trips the CSV fields of a match record (shots are app-only)', () => {
    const r = rec();
    const [back] = matchesFromCsv(matchesToCsv([r]), () => 'new-id', () => 0);
    const { shots: _s, created_at: _c, updated_at: _u, ...csvPart } = r;
    expect(back).toMatchObject(csvPart);
    expect(back.shots).toEqual([]);
  });

  it('imports a hand-filled row from the paper template: 1/0 booleans, empty id, ; lists', () => {
    const header = schema.match.map((f) => f.key);
    const row: Record<string, string> = Object.fromEntries(header.map((k) => [k, '']));
    Object.assign(row, {
      event_code: 'MXTOQ', match_label: 'Q2', alliance: 'blue', team_number: '22572', scout_name: 'Luis',
      auto_start_tile: 'a6', auto_leave: '1', auto_pollen_in_cell: '3', teleop_tip_ball_counts: '8; 8',
      robot_status: 'operational', card: 'none', driver_skill: '5',
    });
    const csv = header.join(',') + '\n' + header.map((k) => row[k]).join(',') + '\n';
    const [r] = matchesFromCsv(csv, () => 'gen-1', () => 0);
    expect(r).toMatchObject({
      record_id: 'gen-1', schema_version: 1, team_number: 22572, auto_start_tile: 'A6', auto_leave: true,
      auto_pollen_in_cell: 3, auto_shots_attempted: 0, teleop_tip_ball_counts: [8, 8], driver_skill: 5,
      auto_park: null, end_flower_owned: null,
    });
  });

  it('rejects a CSV whose header is not ours', () => {
    expect(() => matchesFromCsv('a,b\n1,2', () => 'x', () => 0)).toThrow(/encabezado/);
  });
});
