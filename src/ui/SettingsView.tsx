import { useState } from 'react';
import type { EventData } from '../data/ftcscout';

export interface Settings {
  scoutName: string;
  teamNumber: number;
  eventCode: string;
}

export function SettingsView({ settings, event, onChange, onRefresh }: {
  settings: Settings;
  event: EventData | null;
  onChange: (s: Settings) => Promise<void>;
  onRefresh: () => Promise<string>;
}) {
  const [draft, setDraft] = useState(settings);
  const [msg, setMsg] = useState('');
  const [busy, setBusy] = useState(false);
  return (
    <section className="view">
      <h2>Ajustes</h2>
      <div className="card form">
        <label className="field">
          <span className="field-label">Tu nombre (scout)</span>
          <input data-testid="set-scout" value={draft.scoutName} onChange={(e) => setDraft({ ...draft, scoutName: e.target.value })} />
        </label>
        <label className="field">
          <span className="field-label">Nuestro equipo</span>
          <input data-testid="set-team" inputMode="numeric" value={draft.teamNumber} onChange={(e) => setDraft({ ...draft, teamNumber: Number(e.target.value) || 0 })} />
        </label>
        <label className="field">
          <span className="field-label">Evento (clave FTCScout)</span>
          <input data-testid="set-event" value={draft.eventCode} onChange={(e) => setDraft({ ...draft, eventCode: e.target.value.toUpperCase().trim() })} />
        </label>
        <button type="button" className="primary" data-testid="save-settings" onClick={() => void onChange(draft).then(() => setMsg('Guardado'))}>Guardar</button>
      </div>
      <div className="card">
        <h3>Datos de FTCScout</h3>
        <p data-testid="event-source">
          {event ? `${event.name} · ${event.teams.length} equipos · ${event.matches.length} matches · fuente: ${event.source} (${event.fetchedAt.slice(0, 16).replace('T', ' ')})` : 'Sin datos'}
        </p>
        <button
          type="button"
          data-testid="refresh-ftcscout"
          disabled={busy}
          onClick={() => {
            setBusy(true);
            void onRefresh().then((m) => { setMsg(m); setBusy(false); });
          }}
        >
          {busy ? 'Actualizando…' : 'Actualizar desde FTCScout'}
        </button>
      </div>
      {msg ? <p className="message" data-testid="settings-message">{msg}</p> : null}
      <p className="muted small">Los datos viven solo en este iPad. Exporta el archivo al final de cada bloque de matches (Safari puede borrar datos de sitios que no se usan en días).</p>
    </section>
  );
}
