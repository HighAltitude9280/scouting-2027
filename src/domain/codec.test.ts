import { describe, expect, it } from 'vitest';
import { newMatchRecord, newPitRecord } from './records';
import { applyShots } from './shots';
import {
  QrAssembler, decodeBundle, encodeBundle, encodeRecordQr, mergeMatches, mergePits,
} from './codec';
import type { MatchRecord, Shot } from './types';

const rec = (id: string, updated: string, extra: Partial<MatchRecord> = {}): MatchRecord => ({
  ...newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => id, () => 0),
  match_label: 'Q1', alliance: 'blue', team_number: 22572, updated_at: updated, ...extra,
});

describe('QR', () => {
  it('round-trips a record through one or more QR payloads', () => {
    const r = rec('abc', '2026-12-18T10:00:00Z', { notes: 'Se atora en bordes — ñ' });
    const asm = new QrAssembler();
    let out: MatchRecord | null = null;
    for (const part of encodeRecordQr(r)) out = asm.add(part);
    expect(out).toEqual(r);
  });

  it('splits a long record into parts that each fit a QR, in any order', () => {
    const shots: Shot[] = Array.from({ length: 400 }, (_, i) => ({ t: 1_734_500_000_000 + i * 997, phase: 'teleop', made: i % 3 !== 0, piece: i % 3 ? 'pollen' : null }));
    const r = applyShots(rec('long', '2026-12-18T10:00:00Z', { shots, notes: 'x'.repeat(3000) }));
    const parts = encodeRecordQr(r, 800);
    expect(parts.length).toBeGreaterThan(1);
    parts.forEach((p) => expect(p.length).toBeLessThanOrEqual(800));
    const asm = new QrAssembler();
    const results = [...parts].reverse().map((p) => asm.add(p));
    expect(results.slice(0, -1).every((x) => x === null)).toBe(true);
    expect(results.at(-1)).toEqual(r);
    expect(asm.progress('long')).toEqual({ have: parts.length, total: parts.length });
  });

  it('rejects text that is not one of our QR codes', () => {
    expect(() => new QrAssembler().add('https://example.com')).toThrow();
  });
});

describe('file bundle', () => {
  it('round-trips matches and pits with photos', () => {
    const pit = { ...newPitRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => 0), team_number: 24094, photos: { 'a.jpg': 'data:image/jpeg;base64,AAAA' }, photo_files: ['a.jpg'] };
    const text = encodeBundle({ matches: [rec('1', 't1')], pits: [pit] }, () => '2026-12-18T12:00:00Z');
    expect(decodeBundle(text)).toEqual({ matches: [rec('1', 't1')], pits: [pit] });
  });

  it('rejects files from something else', () => {
    expect(() => decodeBundle('{"hello":1}')).toThrow(/archivo/);
  });
});

describe('merge', () => {
  it('adds new ids, keeps the newer copy of an existing id, and never duplicates', () => {
    const mine = [rec('a', '2026-12-18T10:00:00Z'), rec('b', '2026-12-18T10:00:00Z', { notes: 'old' })];
    const incoming = [rec('b', '2026-12-18T11:00:00Z', { notes: 'new' }), rec('c', '2026-12-18T09:00:00Z'), rec('a', '2026-12-18T09:00:00Z', { notes: 'stale' })];
    const { records, added, updated, unchanged } = mergeMatches(mine, incoming);
    expect(records.map((r) => [r.record_id, r.notes])).toEqual([['a', ''], ['b', 'new'], ['c', '']]);
    expect({ added, updated, unchanged }).toEqual({ added: 1, updated: 1, unchanged: 1 });
    expect(mergeMatches(records, records).records).toHaveLength(3);
  });

  it('merges pits by event and team, newer wins', () => {
    const p = (team: number, updated: string, notes: string) => ({ ...newPitRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }, () => 0), team_number: team, updated_at: updated, notes });
    const { records } = mergePits([p(1, 't1', 'x')], [p(1, 't2', 'y'), p(2, 't1', 'z')]);
    expect(records.map((r) => [r.team_number, r.notes])).toEqual([[1, 'y'], [2, 'z']]);
  });
});
