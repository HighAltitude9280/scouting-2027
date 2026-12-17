import schema from './esquema.json';
import { SCHEMA_VERSION, newId, newMatchRecord } from './records';
import type { MatchRecord, PitRecord } from './types';

type Field = { key: string; type: string };

function cell(v: unknown): string {
  let s: string;
  if (v === null || v === undefined) s = '';
  else if (typeof v === 'boolean') s = v ? '1' : '0';
  else if (Array.isArray(v)) s = v.join(';');
  else s = String(v);
  return /[",\r\n]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
}

function toCsv(fields: Field[], rows: object[]): string {
  const lines = [fields.map((f) => f.key).join(',')];
  for (const r of rows) lines.push(fields.map((f) => cell((r as Record<string, unknown>)[f.key])).join(','));
  return lines.join('\r\n') + '\r\n';
}

export const matchesToCsv = (rows: MatchRecord[]) => toCsv(schema.match, rows);
export const pitsToCsv = (rows: PitRecord[]) => toCsv(schema.pit, rows);

/** RFC 4180-ish parser (quotes, escaped quotes, CRLF or LF). */
export function parseCsv(text: string): string[][] {
  const rows: string[][] = [];
  let row: string[] = [];
  let field = '';
  let quoted = false;
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) {
      if (c === '"' && text[i + 1] === '"') { field += '"'; i++; }
      else if (c === '"') quoted = false;
      else field += c;
    } else if (c === '"') quoted = true;
    else if (c === ',') { row.push(field); field = ''; }
    else if (c === '\n' || c === '\r') {
      if (c === '\r' && text[i + 1] === '\n') i++;
      row.push(field); rows.push(row); row = []; field = '';
    } else field += c;
  }
  if (field !== '' || row.length) { row.push(field); rows.push(row); }
  return rows.filter((r) => r.some((x) => x.trim() !== ''));
}

function parseValue(f: Field, raw: string): unknown {
  const s = raw.trim();
  switch (f.type) {
    case 'int':
    case 'int_range':
    case 'float':
      return s === '' ? null : Number(s);
    case 'bool':
      return s === '' ? null : ['1', 'true', 'si', 'sí', 'yes'].includes(s.toLowerCase());
    case 'int_list':
    case 'float_list':
      return s === '' ? [] : s.split(';').map((x) => Number(x.trim())).filter((x) => Number.isFinite(x));
    case 'string_list':
    case 'multi_enum':
      return s === '' ? [] : s.split(';').map((x) => x.trim()).filter(Boolean);
    case 'tile':
      return s === '' ? null : s.toUpperCase();
    case 'enum':
      return s === '' ? null : s;
    default:
      return raw;
  }
}

/** Imports match rows from a CSV with our header (app export or paper template). */
export function matchesFromCsv(text: string, makeId: () => string = newId, now: () => number = Date.now): MatchRecord[] {
  const [header, ...rows] = parseCsv(text);
  const expected = schema.match.map((f) => f.key);
  if (!header || expected.some((k) => !header.includes(k))) {
    throw new Error('El encabezado del CSV no coincide con la plantilla de scouting');
  }
  return rows.map((cells) => {
    const r = newMatchRecord({ event_code: '', scout_name: '' }, makeId, now) as unknown as Record<string, unknown>;
    for (const f of schema.match) {
      const raw = cells[header.indexOf(f.key)] ?? '';
      if (f.key === 'record_id' || f.key === 'schema_version') continue;
      const v = parseValue(f, raw);
      // Empty counters stay 0 (the template leaves them blank when nothing happened).
      if (v === null && typeof r[f.key] === 'number') continue;
      r[f.key] = v;
    }
    const id = cells[header.indexOf('record_id')]?.trim();
    if (id) r.record_id = id;
    r.schema_version = SCHEMA_VERSION;
    return r as unknown as MatchRecord;
  });
}
