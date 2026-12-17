import { describe, expect, it } from 'vitest';
import { newMatchRecord } from './records';
import { isComplete, missingRequired } from './validate';

const filled = () => ({
  ...newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => 'id', () => 0),
  match_label: 'Q3',
  alliance: 'red' as const,
  team_number: 26333,
  auto_start_tile: 'C2',
  auto_leave: false,
  robot_status: 'operational' as const,
  card: 'none' as const,
  driver_skill: 3,
});

describe('missingRequired', () => {
  it('lists every required match field of a new record by its Spanish label', () => {
    const missing = missingRequired(newMatchRecord({ event_code: 'MXTOQ', scout_name: '' }, () => 'id', () => 0));
    expect(missing).toEqual([
      'Match', 'Alianza', 'Equipo', 'Scout', 'Casilla de inicio',
      'LEAVE (se despegó del muro)', 'Estatus del robot', 'Tarjeta', 'Habilidad del piloto (1–5)',
    ]);
  });

  it('is empty when all required fields are set', () => {
    expect(missingRequired(filled())).toEqual([]);
    expect(isComplete(filled())).toBe(true);
  });

  it('false is a valid answer for a required yes/no field', () => {
    expect(missingRequired({ ...filled(), auto_leave: false })).toEqual([]);
  });

  it('rejects whitespace-only text and out-of-range values', () => {
    expect(missingRequired({ ...filled(), scout_name: '  ' })).toEqual(['Scout']);
    expect(missingRequired({ ...filled(), driver_skill: 7 })).toEqual(['Habilidad del piloto (1–5)']);
    expect(missingRequired({ ...filled(), auto_start_tile: 'G9' })).toEqual(['Casilla de inicio']);
  });

  it('a no-show only needs the header and status', () => {
    const r = { ...filled(), robot_status: 'no_show' as const, auto_start_tile: null, auto_leave: null, card: null, driver_skill: null };
    expect(missingRequired(r)).toEqual([]);
  });
});
