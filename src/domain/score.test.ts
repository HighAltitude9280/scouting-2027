import { describe, expect, it } from 'vitest';
import { newMatchRecord } from './records';
import { POINTS, robotPoints } from './score';

const base = () => newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => 'id', () => 0);

describe('POINTS (Competition Manual TU13, Table 10-2)', () => {
  it('matches the manual', () => {
    expect(POINTS).toMatchObject({
      leave_auto: 3, park_auto: 5, park_teleop: 5, hive_tip: 20,
      ball_remaining_in_cell_teleop: 2, bottom_nectar_bonus: 5,
      ball_in_owned_flower: 2, ball_in_garden: 1, balls_per_tip_assumed: 8,
    });
  });
});

describe('robotPoints', () => {
  it('is zero for an empty record', () => {
    expect(robotPoints(base())).toEqual({ auto: 0, teleop: 0, endgame: 0, total: 0 });
  });

  it('LEAVE is 3 and AUTO PARK is 5', () => {
    const r = { ...base(), auto_leave: true, auto_park: true };
    expect(robotPoints(r).auto).toBe(8);
  });

  it('each ball in the CELL is worth one eighth of a TIP (2.5) in AUTO and TELEOP', () => {
    const r = { ...base(), auto_pollen_in_cell: 3, auto_nectar_in_cell: 1, teleop_pollen_in_cell: 8 };
    const p = robotPoints(r);
    expect(p.auto).toBe(10);
    expect(p.teleop).toBe(20);
  });

  it('GARDEN is 1 per ball', () => {
    expect(robotPoints({ ...base(), teleop_garden_balls: 4 }).teleop).toBe(4);
  });

  it('FLOWER balls count 2 each only when the FLOWER is owned', () => {
    const r = { ...base(), end_flower_pollen: 2, end_flower_nectar: 1 };
    expect(robotPoints({ ...r, end_flower_owned: 'yes' as const }).endgame).toBe(6);
    expect(robotPoints({ ...r, end_flower_owned: 'no' as const }).endgame).toBe(0);
    expect(robotPoints({ ...r, end_flower_owned: 'unknown' as const }).endgame).toBe(0);
  });

  it('final PARK is 5 and Bottom NECTAR bonus is 5', () => {
    const r = { ...base(), end_park: true, end_bottom_nectar_bonus: true };
    expect(robotPoints(r).endgame).toBe(10);
  });

  it('total is the sum of phases', () => {
    const r = { ...base(), auto_leave: true, teleop_pollen_in_cell: 4, end_park: true };
    expect(robotPoints(r)).toEqual({ auto: 3, teleop: 10, endgame: 5, total: 18 });
  });

  it('a no-show scores zero even with stray inputs', () => {
    const r = { ...base(), robot_status: 'no_show' as const, auto_leave: true };
    expect(robotPoints(r).total).toBe(0);
  });
});
