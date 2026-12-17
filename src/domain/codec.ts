import LZString from 'lz-string';
import { SCHEMA_VERSION } from './records';
import { pitKey } from './types';
import type { MatchRecord, PitRecord } from './types';

// ---------- QR ----------
// Payload: HA1|<record_id>|<part>|<total>|<chunk of lz-compressed JSON>
const QR_PREFIX = 'HA1';
export const DEFAULT_QR_MAX = 900; // characters per QR; comfortable for an iPad camera

export function encodeRecordQr(r: MatchRecord, maxLen = DEFAULT_QR_MAX): string[] {
  const data = LZString.compressToEncodedURIComponent(JSON.stringify(r));
  const headerLen = `${QR_PREFIX}|${r.record_id}|99|99|`.length;
  const room = maxLen - headerLen;
  if (room < 50) throw new Error('QR demasiado chico');
  const chunks: string[] = [];
  for (let i = 0; i < data.length; i += room) chunks.push(data.slice(i, i + room));
  if (chunks.length > 99) throw new Error('Registro demasiado grande para QR: usa archivo');
  return chunks.map((c, i) => `${QR_PREFIX}|${r.record_id}|${i + 1}|${chunks.length}|${c}`);
}

/** Collects QR parts (any order, repeats allowed) and returns the record once complete. */
export class QrAssembler {
  private parts = new Map<string, { total: number; chunks: Map<number, string> }>();

  add(text: string): MatchRecord | null {
    const m = /^HA1\|([^|]+)\|(\d+)\|(\d+)\|(.*)$/s.exec(text.trim());
    if (!m) throw new Error('Este QR no es de la app de scouting');
    const [, id, partS, totalS, chunk] = m;
    const part = Number(partS);
    const total = Number(totalS);
    const entry = this.parts.get(id) ?? { total, chunks: new Map<number, string>() };
    entry.chunks.set(part, chunk);
    this.parts.set(id, entry);
    if (entry.chunks.size < entry.total) return null;
    const joined = Array.from({ length: entry.total }, (_, i) => entry.chunks.get(i + 1) ?? '').join('');
    const json = LZString.decompressFromEncodedURIComponent(joined);
    if (!json) throw new Error('QR incompleto o dañado');
    return JSON.parse(json) as MatchRecord;
  }

  progress(id: string): { have: number; total: number } | null {
    const e = this.parts.get(id);
    return e ? { have: e.chunks.size, total: e.total } : null;
  }
}

// ---------- File bundle ----------
const BUNDLE_FORMAT = 'scouting-2027';

export interface Bundle {
  matches: MatchRecord[];
  pits: PitRecord[];
}

export function encodeBundle(b: Bundle, now: () => string = () => new Date().toISOString()): string {
  return JSON.stringify({ format: BUNDLE_FORMAT, schema_version: SCHEMA_VERSION, exported_at: now(), ...b });
}

export function decodeBundle(text: string): Bundle {
  let obj: unknown;
  try {
    obj = JSON.parse(text);
  } catch {
    throw new Error('El archivo no es JSON');
  }
  const o = obj as { format?: string; matches?: unknown; pits?: unknown };
  if (o.format !== BUNDLE_FORMAT || !Array.isArray(o.matches) || !Array.isArray(o.pits)) {
    throw new Error('Este archivo no es un respaldo de la app de scouting');
  }
  return { matches: o.matches as MatchRecord[], pits: o.pits as PitRecord[] };
}

// ---------- Merge ----------
export interface MergeResult<T> {
  records: T[];
  added: number;
  updated: number;
  unchanged: number;
}

function mergeBy<T extends { updated_at: string }>(mine: T[], incoming: T[], key: (x: T) => string): MergeResult<T> {
  const out = new Map(mine.map((r) => [key(r), r] as const));
  let added = 0;
  let updated = 0;
  let unchanged = 0;
  for (const r of incoming) {
    const k = key(r);
    const cur = out.get(k);
    if (!cur) {
      out.set(k, r);
      added++;
    } else if (r.updated_at > cur.updated_at) {
      out.set(k, r);
      updated++;
    } else {
      unchanged++;
    }
  }
  return { records: [...out.values()], added, updated, unchanged };
}

export const mergeMatches = (mine: MatchRecord[], incoming: MatchRecord[]) => mergeBy(mine, incoming, (r) => r.record_id);
export const mergePits = (mine: PitRecord[], incoming: PitRecord[]) => mergeBy(mine, incoming, pitKey);
