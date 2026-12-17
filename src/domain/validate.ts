import schema from './esquema.json';
import { TILE_RE } from './records';
import type { MatchRecord } from './types';

type Field = (typeof schema.match)[number];

// Fields that still matter when the robot did not show up.
const NO_SHOW_REQUIRED = new Set(['event_code', 'match_label', 'alliance', 'team_number', 'scout_name', 'robot_status']);

function isSet(field: Field, value: unknown): boolean {
  if (value === null || value === undefined) return false;
  switch (field.type) {
    case 'string':
    case 'text':
      return String(value).trim() !== '';
    case 'tile':
      return TILE_RE.test(String(value));
    case 'int_range':
      return typeof value === 'number' && value >= (field.min ?? -Infinity) && value <= (field.max ?? Infinity);
    case 'int':
      return typeof value === 'number' && Number.isFinite(value) && value > 0;
    case 'enum':
      return (field.values ?? []).includes(String(value));
    default:
      return true;
  }
}

/** Spanish labels of required fields that are still missing, in schema order. */
export function missingRequired(r: MatchRecord): string[] {
  const noShow = r.robot_status === 'no_show';
  return schema.match
    .filter((f) => f.required && f.paper !== false)
    .filter((f) => !noShow || NO_SHOW_REQUIRED.has(f.key))
    .filter((f) => !isSet(f, (r as unknown as Record<string, unknown>)[f.key]))
    .map((f) => f.label);
}

export function isComplete(r: MatchRecord): boolean {
  return missingRequired(r).length === 0;
}
