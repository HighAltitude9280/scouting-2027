import 'fake-indexeddb/auto';
import { beforeEach, describe, expect, it } from 'vitest';
import { newMatchRecord, newPitRecord } from '../domain/records';
import { openStore, type Store } from './db';
import type { EventData } from './ftcscout';

let store: Store;
let i = 0;

beforeEach(async () => {
  store = await openStore(`test-${i++}`);
});

describe('store', () => {
  it('saves, lists and deletes match records', async () => {
    const r = { ...newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }), match_label: 'Q1' };
    await store.putMatch(r);
    expect(await store.listMatches()).toEqual([r]);
    await store.putMatch({ ...r, notes: 'editado' });
    expect((await store.listMatches())[0].notes).toBe('editado');
    await store.deleteMatch(r.record_id);
    expect(await store.listMatches()).toEqual([]);
  });

  it('keeps one pit record per event and team', async () => {
    const p = { ...newPitRecord({ event_code: 'MXTOQ', scout_name: 'Ana' }), team_number: 24094 };
    await store.putPit(p);
    await store.putPit({ ...p, notes: 'v2' });
    const pits = await store.listPits();
    expect(pits).toHaveLength(1);
    expect(pits[0].notes).toBe('v2');
  });

  it('remembers settings and the last event data', async () => {
    expect(await store.getSetting('scout_name')).toBeUndefined();
    await store.setSetting('scout_name', 'Luis');
    expect(await store.getSetting('scout_name')).toBe('Luis');
    const ev: EventData = { code: 'MXTOQ', name: 'Toluca', fetchedAt: 't', source: 'live', teams: [], matches: [] };
    await store.putEvent(ev);
    expect(await store.getEvent('MXTOQ')).toEqual(ev);
  });

  it('tracks which records were exported', async () => {
    const r = newMatchRecord({ event_code: 'MXTOQ', scout_name: 'Ana' });
    await store.putMatch(r);
    expect(await store.unexportedCount()).toBe(1);
    await store.markExported([r.record_id], r.updated_at);
    expect(await store.unexportedCount()).toBe(0);
    await store.putMatch({ ...r, updated_at: '2099-01-01T00:00:00Z' });
    expect(await store.unexportedCount()).toBe(1);
  });
});
