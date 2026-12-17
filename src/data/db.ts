import { openDB, type IDBPDatabase } from 'idb';
import { pitKey } from '../domain/types';
import type { MatchRecord, PitRecord } from '../domain/types';
import type { EventData } from './ftcscout';

const VERSION = 1;

export interface Store {
  putMatch(r: MatchRecord): Promise<void>;
  listMatches(): Promise<MatchRecord[]>;
  deleteMatch(id: string): Promise<void>;
  putPit(p: PitRecord): Promise<void>;
  listPits(): Promise<PitRecord[]>;
  getSetting<T = string>(key: string): Promise<T | undefined>;
  setSetting(key: string, value: unknown): Promise<void>;
  putEvent(e: EventData): Promise<void>;
  getEvent(code: string): Promise<EventData | undefined>;
  markExported(ids: string[], upTo: string): Promise<void>;
  unexportedCount(): Promise<number>;
}

export async function openStore(name = 'scouting-2027'): Promise<Store> {
  const db: IDBPDatabase = await openDB(name, VERSION, {
    upgrade(d) {
      d.createObjectStore('matches', { keyPath: 'record_id' });
      d.createObjectStore('pits', { keyPath: 'key' });
      d.createObjectStore('settings');
      d.createObjectStore('events', { keyPath: 'code' });
      d.createObjectStore('exported'); // record_id -> updated_at at last export
    },
  });
  return {
    async putMatch(r) {
      await db.put('matches', r);
    },
    async listMatches() {
      const all = (await db.getAll('matches')) as MatchRecord[];
      return all.sort((a, b) => a.created_at.localeCompare(b.created_at));
    },
    async deleteMatch(id) {
      await db.delete('matches', id);
    },
    async putPit(p) {
      await db.put('pits', { ...p, key: pitKey(p) });
    },
    async listPits() {
      const all = (await db.getAll('pits')) as (PitRecord & { key?: string })[];
      return all.map(({ key: _k, ...p }) => p as PitRecord);
    },
    async getSetting<T>(key: string) {
      return (await db.get('settings', key)) as T | undefined;
    },
    async setSetting(key, value) {
      await db.put('settings', value, key);
    },
    async putEvent(e) {
      await db.put('events', e);
    },
    async getEvent(code) {
      return (await db.get('events', code)) as EventData | undefined;
    },
    async markExported(ids, upTo) {
      const tx = db.transaction('exported', 'readwrite');
      await Promise.all(ids.map((id) => tx.store.put(upTo, id)));
      await tx.done;
    },
    async unexportedCount() {
      const matches = (await db.getAll('matches')) as MatchRecord[];
      let n = 0;
      for (const r of matches) {
        const at = (await db.get('exported', r.record_id)) as string | undefined;
        if (!at || at < r.updated_at) n++;
      }
      return n;
    },
  };
}
