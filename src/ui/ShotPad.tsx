import type { MatchRecord, Piece, ShotPhase } from '../domain/types';

export function ShotPad({ record, phase, onShot, onUndo }: {
  record: MatchRecord;
  phase: ShotPhase;
  onShot: (made: boolean, piece: Piece | null) => void;
  onUndo: () => void;
}) {
  const p = phase === 'auto' ? 'auto' : 'teleop';
  const attempts = record[`${p}_shots_attempted`];
  const pollen = record[`${p}_pollen_in_cell`];
  const nectar = record[`${p}_nectar_in_cell`];
  const made = pollen + nectar;
  return (
    <div className="shotpad" data-testid={`shotpad-${phase}`}>
      <div className="shot-buttons">
        <button type="button" className="shot miss" data-testid={`shot-${phase}-miss`} onClick={() => onShot(false, null)}>Falló</button>
        <button type="button" className="shot pollen" data-testid={`shot-${phase}-pollen`} onClick={() => onShot(true, 'pollen')}>POLLEN dentro</button>
        <button type="button" className="shot nectar" data-testid={`shot-${phase}-nectar`} onClick={() => onShot(true, 'nectar')}>NECTAR dentro</button>
        <button type="button" className="shot undo" data-testid={`shot-${phase}-undo`} onClick={onUndo}>Deshacer</button>
      </div>
      <div className="shot-stats" data-testid={`shot-${phase}-stats`}>
        Intentados <b>{attempts}</b> · Dentro <b>{made}</b> (POLLEN {pollen}, NECTAR {nectar}) · Acierto{' '}
        <b>{attempts ? `${Math.round((100 * made) / attempts)} %` : '—'}</b>
        {phase === 'teleop' ? (
          <>
            {' '}· Ciclos <b>{record.teleop_cycle_times_s.length ? record.teleop_cycle_times_s.join(' s, ') + ' s' : '—'}</b>
          </>
        ) : null}
      </div>
    </div>
  );
}
