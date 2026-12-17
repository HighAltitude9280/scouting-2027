import { describe, expect, it } from 'vitest';
import { newMatchRecord } from './records';
import { applyShots, cycleTimes, undoLastShot } from './shots';
import type { Shot } from './types';

const s = (t: number, made: boolean, piece: Shot['piece'] = made ? 'pollen' : null, phase: Shot['phase'] = 'teleop'): Shot => ({ t, phase, made, piece });

describe('cycleTimes', () => {
  it('groups shots less than 3 s apart into one burst and measures burst to burst', () => {
    const shots = [s(0, true), s(500, true), s(900, false), s(20_000, true), s(20_400, true), s(41_500, true)];
    expect(cycleTimes(shots)).toEqual([20, 21.5]);
  });

  it('ignores AUTO shots and returns nothing for a single burst', () => {
    expect(cycleTimes([s(0, true, 'pollen', 'auto'), s(10_000, true, 'pollen', 'auto')])).toEqual([]);
    expect(cycleTimes([s(0, true), s(1000, true)])).toEqual([]);
  });

  it('sorts by time before grouping', () => {
    expect(cycleTimes([s(30_000, true), s(0, true)])).toEqual([30]);
  });

  it('takes a configurable burst gap', () => {
    expect(cycleTimes([s(0, true), s(4000, true)], 5000)).toEqual([]);
  });
});

describe('applyShots', () => {
  it('derives attempts and makes per phase and piece, and cycle times', () => {
    const base = newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => 'id', () => 0);
    const shots = [
      s(0, true, 'pollen', 'auto'), s(100, false, null, 'auto'), s(200, true, 'nectar', 'auto'),
      s(40_000, true), s(40_300, false), s(70_000, true, 'nectar'),
    ];
    const r = applyShots({ ...base, shots });
    expect(r).toMatchObject({
      auto_shots_attempted: 3, auto_pollen_in_cell: 1, auto_nectar_in_cell: 1,
      teleop_shots_attempted: 3, teleop_pollen_in_cell: 1, teleop_nectar_in_cell: 1,
      teleop_cycle_times_s: [30],
    });
  });

  it('undoLastShot removes only the newest shot of that phase', () => {
    const shots = [s(0, true, 'pollen', 'auto'), s(10, true), s(20, false)];
    expect(undoLastShot(shots, 'teleop')).toEqual([s(0, true, 'pollen', 'auto'), s(10, true)]);
    expect(undoLastShot(shots, 'auto')).toEqual([s(10, true), s(20, false)]);
    expect(undoLastShot([], 'auto')).toEqual([]);
  });
});
