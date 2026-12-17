import { useMemo, useState } from 'react';
import schema from '../domain/esquema.json';
import { newMatchRecord } from '../domain/records';
import { applyShots, undoLastShot } from '../domain/shots';
import { missingRequired } from '../domain/validate';
import { robotPoints } from '../domain/score';
import type { MatchRecord, Piece, ShotPhase } from '../domain/types';
import type { EventData } from '../data/ftcscout';
import { FieldInput, type FieldDef } from './fields';
import { ShotPad } from './ShotPad';

const FIELDS = schema.match as FieldDef[];
const byKey = (k: string) => FIELDS.find((f) => f.key === k)!;
// Counters replaced by the shot pad (derived from the shot log).
const SHOT_DERIVED = new Set([
  'auto_shots_attempted', 'auto_pollen_in_cell', 'auto_nectar_in_cell',
  'teleop_shots_attempted', 'teleop_pollen_in_cell', 'teleop_nectar_in_cell', 'teleop_cycle_times_s',
]);
const PHASES: { id: 'auto' | 'teleop' | 'endgame'; label: string }[] = [
  { id: 'auto', label: 'AUTO' },
  { id: 'teleop', label: 'TELEOP' },
  { id: 'endgame', label: 'ENDGAME' },
];

export function CaptureView({ records, event, eventCode, scoutName, onSave, onDelete }: {
  records: MatchRecord[];
  event: EventData | null;
  eventCode: string;
  scoutName: string;
  onSave: (r: MatchRecord) => Promise<void>;
  onDelete: (id: string) => Promise<void>;
}) {
  const [editing, setEditing] = useState<MatchRecord | null>(null);

  if (editing) {
    return (
      <Editor
        record={editing}
        event={event}
        onChange={async (r) => {
          const next = { ...r, updated_at: new Date().toISOString() };
          setEditing(next);
          await onSave(next);
        }}
        onClose={() => setEditing(null)}
        onNext={async () => {
          const r = newMatchRecord({ event_code: eventCode, scout_name: editing.scout_name || scoutName });
          await onSave(r);
          setEditing(r);
        }}
      />
    );
  }

  const mine = records.filter((r) => r.event_code === eventCode).slice().reverse();
  return (
    <section className="view">
      <div className="toolbar">
        <h2>Captura de match · {eventCode}</h2>
        <button
          type="button"
          className="primary"
          data-testid="new-record"
          onClick={async () => {
            const r = newMatchRecord({ event_code: eventCode, scout_name: scoutName });
            await onSave(r);
            setEditing(r);
          }}
        >
          + Nuevo registro
        </button>
      </div>
      {mine.length === 0 ? <p className="muted">Todavía no hay registros en este dispositivo.</p> : null}
      <ul className="record-list" data-testid="record-list">
        {mine.map((r) => {
          const missing = missingRequired(r);
          return (
            <li key={r.record_id} data-testid="record-item">
              <span className="rl-main">
                <b>{r.match_label || '¿match?'}</b> · {r.team_number ?? '¿equipo?'} ·{' '}
                <span className={r.alliance ?? ''}>{r.alliance === 'red' ? 'Roja' : r.alliance === 'blue' ? 'Azul' : '¿alianza?'}</span> ·{' '}
                {robotPoints(r).total.toFixed(1)} pts
              </span>
              <span className={`badge ${missing.length ? 'warn' : 'ok'}`}>{missing.length ? `Falta completar (${missing.length})` : 'Completo'}</span>
              <button type="button" onClick={() => setEditing(r)}>Editar</button>
              <button
                type="button"
                className="danger"
                onClick={() => {
                  if (confirm(`¿Borrar el registro ${r.match_label} · ${r.team_number}? No se puede deshacer.`)) void onDelete(r.record_id);
                }}
              >
                Borrar
              </button>
            </li>
          );
        })}
      </ul>
    </section>
  );
}

function Editor({ record, event, onChange, onClose, onNext }: {
  record: MatchRecord;
  event: EventData | null;
  onChange: (r: MatchRecord) => void;
  onClose: () => void;
  onNext: () => void;
}) {
  const [phase, setPhase] = useState<'auto' | 'teleop' | 'endgame'>('auto');
  const missing = missingRequired(record);
  const set = (key: string, value: unknown) => onChange({ ...record, [key]: value } as MatchRecord);
  const shot = (p: ShotPhase, made: boolean, piece: Piece | null) =>
    onChange(applyShots({ ...record, shots: [...record.shots, { t: Date.now(), phase: p, made, piece }] }));
  const undo = (p: ShotPhase) => onChange(applyShots({ ...record, shots: undoLastShot(record.shots, p) }));

  const scheduled = useMemo(() => event?.matches.find((m) => m.label === record.match_label) ?? null, [event, record.match_label]);
  const allianceTeams = scheduled && record.alliance ? (record.alliance === 'red' ? scheduled.red : scheduled.blue) : [];
  const teamName = event?.teams.find((t) => t.teamNumber === record.team_number)?.name;

  const phaseFields = FIELDS.filter((f) => f.key !== 'schema_version' && f.key !== 'record_id' && (f as { phase?: string }).phase === phase && !SHOT_DERIVED.has(f.key));
  const pts = robotPoints(record);

  return (
    <section className="view editor" data-testid="editor">
      <div className="header-row">
        <label className="field">
          <span className="field-label">Match<span className="req"> *</span></span>
          <input
            data-testid="f-match_label"
            list="match-labels"
            value={record.match_label}
            placeholder="Q12"
            onChange={(e) => set('match_label', e.target.value.toUpperCase().trim())}
          />
          <datalist id="match-labels">
            {event?.matches.map((m) => <option key={m.label} value={m.label} />)}
          </datalist>
        </label>
        <FieldInput field={byKey('alliance')} value={record.alliance} onChange={(v) => set('alliance', v)} />
        <div className="field" role="group" aria-labelledby="team-label">
          <span className="field-label" id="team-label">Equipo<span className="req"> *</span></span>
          {allianceTeams.length ? (
            <div className="choice" data-testid="team-from-schedule">
              {allianceTeams.map((n) => (
                <button key={n} type="button" className={`opt ${record.team_number === n ? 'on' : ''}`} onClick={() => set('team_number', n)}>{n}</button>
              ))}
            </div>
          ) : null}
          <input
            data-testid="f-team_number"
            aria-labelledby="team-label"
            inputMode="numeric"
            list="event-teams"
            value={record.team_number ?? ''}
            onChange={(e) => set('team_number', e.target.value.trim() === '' ? null : Number(e.target.value))}
          />
          <datalist id="event-teams">
            {event?.teams.map((t) => <option key={t.teamNumber} value={t.teamNumber}>{t.name}</option>)}
          </datalist>
          {teamName ? <span className="help">{teamName}</span> : null}
        </div>
        <label className="field">
          <span className="field-label">Scout<span className="req"> *</span></span>
          <input data-testid="f-scout_name" value={record.scout_name} onChange={(e) => set('scout_name', e.target.value)} />
        </label>
      </div>

      <nav className="phase-tabs">
        {PHASES.map((p) => (
          <button key={p.id} type="button" data-testid={`phase-${p.id}`} className={phase === p.id ? 'on' : ''} onClick={() => setPhase(p.id)}>
            {p.label}
          </button>
        ))}
        <span className="pts" data-testid="points">
          {pts.total.toFixed(1)} pts (AUTO {pts.auto.toFixed(1)} · TELEOP {pts.teleop.toFixed(1)} · END {pts.endgame.toFixed(1)})
        </span>
      </nav>

      <div className="phase-body">
        {phase !== 'endgame' ? (
          <ShotPad record={record} phase={phase} onShot={(m, p) => shot(phase, m, p)} onUndo={() => undo(phase)} />
        ) : null}
        <div className="phase-fields">
          {phaseFields.map((f) => (
            <FieldInput key={f.key} field={f} value={(record as unknown as Record<string, unknown>)[f.key]} onChange={(v) => set(f.key, v)} />
          ))}
        </div>
      </div>

      <footer className="editor-foot">
        <span className={`badge ${missing.length ? 'warn' : 'ok'}`} data-testid="missing">
          {missing.length ? `Falta completar (${missing.length}): ${missing.join(', ')}` : 'Completo · guardado en este iPad'}
        </span>
        <button type="button" data-testid="close-editor" onClick={onClose}>Volver a la lista</button>
        <button type="button" className="primary" data-testid="next-record" disabled={missing.length > 0} onClick={onNext}>
          Guardar y siguiente
        </button>
      </footer>
    </section>
  );
}
