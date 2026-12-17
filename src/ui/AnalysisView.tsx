import { useMemo, useState } from 'react';
import { nextMatchFor, teamSummaries, type TeamSummary } from '../domain/analysis';
import type { MatchRecord, PitRecord } from '../domain/types';
import type { EventData } from '../data/ftcscout';

type SortKey = 'epa' | 'seasonOpr' | 'eventOpr' | 'accuracy' | 'reliability' | 'teamNumber';

const f1 = (x: number | null | undefined) => (x == null ? '—' : x.toFixed(1));
const pct = (x: number | null) => (x == null ? '—' : `${Math.round(x * 100)} %`);

function sortValue(r: TeamSummary, k: SortKey): number {
  switch (k) {
    case 'epa': return r.epa ?? -1;
    case 'seasonOpr': return r.seasonOpr?.tot ?? -1;
    case 'eventOpr': return r.eventOpr?.tot ?? -1;
    case 'accuracy': return r.accuracy ?? -1;
    case 'reliability': return r.reliability ?? -1;
    default: return -r.teamNumber;
  }
}

export function AnalysisView({ records, pits, event, teamNumber }: {
  records: MatchRecord[];
  pits: PitRecord[];
  event: EventData | null;
  teamNumber: number;
}) {
  const [sort, setSort] = useState<SortKey>('seasonOpr');
  const rows = useMemo(() => (event ? teamSummaries(records, event) : []), [records, event]);
  const sorted = [...rows].sort((a, b) => sortValue(b, sort) - sortValue(a, sort));
  if (!event) return <section className="view"><p className="muted">Sin datos del evento. Ve a Ajustes y actualiza FTCScout.</p></section>;

  const next = nextMatchFor(teamNumber, event);
  const byTeam = new Map(rows.map((r) => [r.teamNumber, r]));
  const hasPit = (n: number) => pits.some((p) => p.event_code === event.code && p.team_number === n);
  const lastNote = (n: number) =>
    records.filter((r) => r.event_code === event.code && r.team_number === n && r.notes.trim()).at(-1)?.notes ?? '';
  const startTiles = (n: number) =>
    [...new Set(records.filter((r) => r.event_code === event.code && r.team_number === n && r.auto_start_tile).map((r) => r.auto_start_tile))].join(', ');

  const Th = ({ k, children }: { k: SortKey; children: string }) => (
    <th className={sort === k ? 'sorted' : ''} onClick={() => setSort(k)} role="button">{children}</th>
  );

  return (
    <section className="view">
      <h2>Análisis · {event.name}</h2>
      <p className="muted">
        FTCScout: {event.source === 'live' ? 'en vivo' : event.source === 'cache' ? 'última copia guardada' : 'snapshot del 16-dic'} ({event.fetchedAt.slice(0, 16).replace('T', ' ')}).
        EPA = puntos estimados por robot con nuestro scouting (cada pelota en la CELL vale 2.5).
      </p>

      <div className="card" data-testid="next-match">
        <h3>Próximo match de {teamNumber}</h3>
        {next ? (
          <>
            <p>
              <b>{next.label}</b> · alianza {next.alliance === 'red' ? 'roja' : 'azul'}
              {next.scheduledStartTime ? ` · ${new Date(next.scheduledStartTime).toLocaleTimeString('es-MX', { hour: '2-digit', minute: '2-digit' })}` : ''}
            </p>
            <div className="next-grid">
              {[...next.partners.map((n) => ({ n, side: 'Aliado' })), ...next.rivals.map((n) => ({ n, side: 'Rival' }))].map(({ n, side }) => {
                const r = byTeam.get(n);
                return (
                  <div key={n} className={`team-card ${side === 'Rival' ? 'rival' : 'ally'}`}>
                    <b>{side} {n}</b>
                    <span>{r?.name}</span>
                    <span>OPR temp. {f1(r?.seasonOpr?.tot)} · EPA {f1(r?.epa)} ({r?.scouted ?? 0} m)</span>
                    <span>Acierto {pct(r?.accuracy ?? null)} · Conf. {pct(r?.reliability ?? null)}</span>
                    <span>Inicio AUTO: {startTiles(n) || '—'}</span>
                    {lastNote(n) ? <span className="note">“{lastNote(n)}”</span> : null}
                  </div>
                );
              })}
            </div>
          </>
        ) : (
          <p className="muted">El calendario todavía no está publicado en FTCScout. Actualiza en Ajustes cuando salga.</p>
        )}
      </div>

      <table className="summary" data-testid="summary">
        <thead>
          <tr>
            <Th k="teamNumber">Equipo</Th>
            <th>Nombre</th>
            <Th k="seasonOpr">OPR temp.</Th>
            <th>Rank mundial</th>
            <Th k="eventOpr">OPR evento</Th>
            <th>Scout (m)</th>
            <Th k="epa">EPA</Th>
            <th>Piso–techo</th>
            <th>AUTO</th>
            <Th k="accuracy">Acierto</Th>
            <th>Ciclo</th>
            <Th k="reliability">Conf.</Th>
            <th>Pit</th>
          </tr>
        </thead>
        <tbody>
          {sorted.map((r) => (
            <tr key={r.teamNumber} className={r.teamNumber === teamNumber ? 'us' : ''} data-testid={`row-${r.teamNumber}`}>
              <td>{r.teamNumber}</td>
              <td>{r.name}</td>
              <td>{f1(r.seasonOpr?.tot)}</td>
              <td>{r.seasonOpr?.worldRank ?? '—'}</td>
              <td>{f1(r.eventOpr?.tot)}</td>
              <td>{r.scouted}</td>
              <td data-testid={`epa-${r.teamNumber}`}>{f1(r.epa)}</td>
              <td>{r.floor == null ? '—' : `${f1(r.floor)}–${f1(r.ceiling)}`}</td>
              <td>{f1(r.autoEpa)}</td>
              <td>{pct(r.accuracy)}</td>
              <td>{r.cycleMedian == null ? '—' : `${f1(r.cycleMedian)} s`}</td>
              <td>{pct(r.reliability)}</td>
              <td>{hasPit(r.teamNumber) ? '✓' : ''}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
