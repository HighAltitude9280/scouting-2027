import { useState } from 'react';
import schema from '../domain/esquema.json';
import { newPitRecord } from '../domain/records';
import type { PitRecord } from '../domain/types';
import type { EventData } from '../data/ftcscout';
import { FieldInput, type FieldDef } from './fields';

const FIELDS = (schema.pit as (FieldDef & { phase: string })[]).filter(
  (f) => !['schema_version', 'event_code', 'photo_files'].includes(f.key),
);

/** Downscales a photo to at most `max` px on its long side, as a JPEG data URL. */
async function downscale(file: File, max = 1280): Promise<string> {
  const url = URL.createObjectURL(file);
  try {
    const img = await new Promise<HTMLImageElement>((resolve, reject) => {
      const i = new Image();
      i.onload = () => resolve(i);
      i.onerror = () => reject(new Error('No se pudo leer la foto'));
      i.src = url;
    });
    const scale = Math.min(1, max / Math.max(img.width, img.height));
    const canvas = document.createElement('canvas');
    canvas.width = Math.round(img.width * scale);
    canvas.height = Math.round(img.height * scale);
    canvas.getContext('2d')!.drawImage(img, 0, 0, canvas.width, canvas.height);
    return canvas.toDataURL('image/jpeg', 0.8);
  } finally {
    URL.revokeObjectURL(url);
  }
}

export function PitView({ pits, event, eventCode, scoutName, onSave }: {
  pits: PitRecord[];
  event: EventData | null;
  eventCode: string;
  scoutName: string;
  onSave: (p: PitRecord) => Promise<void>;
}) {
  const [editing, setEditing] = useState<PitRecord | null>(null);
  const [error, setError] = useState('');

  const mine = pits.filter((p) => p.event_code === eventCode);
  const open = (team: number | null) => {
    const existing = mine.find((p) => p.team_number === team);
    const name = event?.teams.find((t) => t.teamNumber === team)?.name ?? '';
    setEditing(existing ?? { ...newPitRecord({ event_code: eventCode, scout_name: scoutName }), team_number: team, team_name: name });
  };

  if (!editing) {
    const teams = event?.teams ?? [];
    return (
      <section className="view">
        <div className="toolbar">
          <h2>Pit · {eventCode}</h2>
          <button type="button" className="primary" data-testid="pit-new" onClick={() => open(null)}>+ Otro equipo</button>
        </div>
        <div className="team-grid" data-testid="pit-teams">
          {teams.map((t) => {
            const done = mine.some((p) => p.team_number === t.teamNumber);
            return (
              <button key={t.teamNumber} type="button" className={`team-card ${done ? 'done' : ''}`} onClick={() => open(t.teamNumber)}>
                <b>{t.teamNumber}</b>
                <span>{t.name}</span>
                <span className="badge">{done ? 'Con pit' : 'Sin pit'}</span>
              </button>
            );
          })}
          {mine.filter((p) => !teams.some((t) => t.teamNumber === p.team_number)).map((p) => (
            <button key={String(p.team_number)} type="button" className="team-card done" onClick={() => setEditing(p)}>
              <b>{p.team_number}</b>
              <span>{p.team_name}</span>
              <span className="badge">Con pit</span>
            </button>
          ))}
        </div>
      </section>
    );
  }

  const set = (key: string, value: unknown) => {
    const next = { ...editing, [key]: value, updated_at: new Date().toISOString() } as PitRecord;
    setEditing(next);
    if (next.team_number) void onSave(next);
  };

  const addPhotos = async (files: FileList | null) => {
    if (!files) return;
    setError('');
    try {
      const photos = { ...editing.photos };
      const names = [...editing.photo_files];
      for (const f of Array.from(files)) {
        const name = `${editing.event_code}-${editing.team_number ?? 'x'}-${Date.now()}-${names.length + 1}.jpg`;
        photos[name] = await downscale(f);
        names.push(name);
      }
      const next = { ...editing, photos, photo_files: names, updated_at: new Date().toISOString() };
      setEditing(next);
      if (next.team_number) await onSave(next);
    } catch (e) {
      setError((e as Error).message);
    }
  };

  return (
    <section className="view editor" data-testid="pit-editor">
      <div className="toolbar">
        <h2>Pit · {editing.team_number ?? 'equipo nuevo'} {editing.team_name}</h2>
        <button type="button" data-testid="pit-close" onClick={() => setEditing(null)}>Volver</button>
      </div>
      {!editing.team_number ? <p className="badge warn">Escribe el número de equipo para que se guarde.</p> : null}
      <div className="phase-fields pit">
        {FIELDS.map((f) => (
          <FieldInput key={f.key} field={f} value={(editing as unknown as Record<string, unknown>)[f.key]} onChange={(v) => set(f.key, v)} />
        ))}
      </div>
      <div className="photos">
        <label className="primary file-btn">
          Tomar o elegir foto
          <input data-testid="pit-photo" type="file" accept="image/*" multiple onChange={(e) => void addPhotos(e.target.files)} hidden />
        </label>
        {error ? <span className="badge warn">{error}</span> : null}
        <div className="thumbs" data-testid="pit-thumbs">
          {editing.photo_files.map((n) => <img key={n} src={editing.photos[n]} alt={n} />)}
        </div>
      </div>
    </section>
  );
}
