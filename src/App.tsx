import { useCallback, useEffect, useState } from 'react';
import { openStore, type Store } from './data/db';
import { fetchEvent, parseSnapshot, type EventData } from './data/ftcscout';
import { mergeMatches, mergePits } from './domain/codec';
import schema from './domain/esquema.json';
import type { MatchRecord, PitRecord } from './domain/types';
import { CaptureView } from './ui/CaptureView';
import { PitView } from './ui/PitView';
import { TransferView } from './ui/TransferView';
import { AnalysisView } from './ui/AnalysisView';
import { SettingsView, type Settings } from './ui/SettingsView';

type Tab = 'capture' | 'pit' | 'transfer' | 'analysis' | 'settings';
const TABS: { id: Tab; label: string }[] = [
  { id: 'capture', label: 'Match' },
  { id: 'pit', label: 'Pit' },
  { id: 'transfer', label: 'Pasar datos' },
  { id: 'analysis', label: 'Análisis' },
  { id: 'settings', label: 'Ajustes' },
];

const DEFAULTS: Settings = { scoutName: '', teamNumber: schema.default_team, eventCode: schema.default_event };

async function loadSnapshot(code: string): Promise<EventData | null> {
  try {
    const res = await fetch(`${import.meta.env.BASE_URL}snapshot/${code}.json`);
    return res.ok ? parseSnapshot(await res.json()) : null;
  } catch {
    return null;
  }
}

export function App() {
  const [store, setStore] = useState<Store | null>(null);
  const [tab, setTab] = useState<Tab>('capture');
  const [settings, setSettings] = useState<Settings>(DEFAULTS);
  const [records, setRecords] = useState<MatchRecord[]>([]);
  const [pits, setPits] = useState<PitRecord[]>([]);
  const [event, setEvent] = useState<EventData | null>(null);
  const [unexported, setUnexported] = useState(0);
  const [online, setOnline] = useState(navigator.onLine);

  const reload = useCallback(async (s: Store) => {
    setRecords(await s.listMatches());
    setPits(await s.listPits());
    setUnexported(await s.unexportedCount());
  }, []);

  const refreshEvent = useCallback(async (s: Store, code: string): Promise<string> => {
    try {
      const live = await fetchEvent(code, schema.season);
      await s.putEvent(live);
      setEvent(live);
      return `FTCScout actualizado: ${live.teams.length} equipos, ${live.matches.length} matches.`;
    } catch (e) {
      const cached = (await s.getEvent(code)) ?? (await loadSnapshot(code));
      if (cached) setEvent((cur) => (cur?.code === code ? cur : { ...cached, source: cached.source === 'live' ? 'cache' : cached.source }));
      return `No se pudo actualizar (${(e as Error).message}). Se usa la última copia.`;
    }
  }, []);

  useEffect(() => {
    void (async () => {
      const s = await openStore();
      const saved = {
        scoutName: (await s.getSetting<string>('scoutName')) ?? DEFAULTS.scoutName,
        teamNumber: (await s.getSetting<number>('teamNumber')) ?? DEFAULTS.teamNumber,
        eventCode: (await s.getSetting<string>('eventCode')) ?? DEFAULTS.eventCode,
      };
      setSettings(saved);
      const cached = await s.getEvent(saved.eventCode);
      const initial = cached ? { ...cached, source: 'cache' as const } : await loadSnapshot(saved.eventCode);
      setEvent(initial);
      await reload(s);
      setStore(s);
      if (navigator.onLine) void refreshEvent(s, saved.eventCode);
    })();
    const on = () => setOnline(true);
    const off = () => setOnline(false);
    window.addEventListener('online', on);
    window.addEventListener('offline', off);
    return () => {
      window.removeEventListener('online', on);
      window.removeEventListener('offline', off);
    };
  }, [reload, refreshEvent]);

  if (!store) return <main className="app"><p className="muted">Cargando…</p></main>;

  return (
    <main className="app">
      <header className="topbar">
        <span className="brand">HighAltitude {settings.teamNumber} · Scouting</span>
        <nav className="tabs">
          {TABS.map((t) => (
            <button key={t.id} type="button" data-testid={`tab-${t.id}`} className={tab === t.id ? 'on' : ''} onClick={() => setTab(t.id)}>
              {t.label}
              {t.id === 'transfer' && unexported ? <span className="dot">{unexported}</span> : null}
            </button>
          ))}
        </nav>
        <span className={`net ${online ? 'on' : 'off'}`} data-testid="net">{online ? 'En línea' : 'Sin red'}</span>
      </header>

      {tab === 'capture' && (
        <CaptureView
          records={records}
          event={event}
          eventCode={settings.eventCode}
          scoutName={settings.scoutName}
          onSave={async (r) => {
            await store.putMatch(r);
            await reload(store);
          }}
          onDelete={async (id) => {
            await store.deleteMatch(id);
            await reload(store);
          }}
        />
      )}
      {tab === 'pit' && (
        <PitView
          pits={pits}
          event={event}
          eventCode={settings.eventCode}
          scoutName={settings.scoutName}
          onSave={async (p) => {
            await store.putPit(p);
            await reload(store);
          }}
        />
      )}
      {tab === 'transfer' && (
        <TransferView
          records={records}
          pits={pits}
          eventCode={settings.eventCode}
          unexported={unexported}
          onExported={async (ids) => {
            await store.markExported(ids, new Date().toISOString());
            await reload(store);
          }}
          onImport={async (inMatches, inPits) => {
            const m = mergeMatches(records, inMatches);
            const p = mergePits(pits, inPits);
            for (const r of m.records) if (inMatches.some((x) => x.record_id === r.record_id)) await store.putMatch(r);
            for (const r of p.records) await store.putPit(r);
            // Imported records came from another device: they are already exported there.
            await store.markExported(inMatches.map((r) => r.record_id), new Date().toISOString());
            await reload(store);
            return `Importados: ${m.added} nuevos, ${m.updated} actualizados, ${m.unchanged} sin cambio (match); ${p.added + p.updated} de pit.`;
          }}
        />
      )}
      {tab === 'analysis' && <AnalysisView records={records} pits={pits} event={event} teamNumber={settings.teamNumber} />}
      {tab === 'settings' && (
        <SettingsView
          settings={settings}
          event={event}
          onChange={async (s) => {
            await store.setSetting('scoutName', s.scoutName);
            await store.setSetting('teamNumber', s.teamNumber);
            await store.setSetting('eventCode', s.eventCode);
            const changedEvent = s.eventCode !== settings.eventCode;
            setSettings(s);
            if (changedEvent) {
              setEvent((await store.getEvent(s.eventCode)) ?? (await loadSnapshot(s.eventCode)));
              void refreshEvent(store, s.eventCode);
            }
          }}
          onRefresh={() => refreshEvent(store, settings.eventCode)}
        />
      )}
    </main>
  );
}
