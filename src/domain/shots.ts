import type { MatchRecord, Shot, ShotPhase } from './types';

export const DEFAULT_BURST_GAP_MS = 3000; // [supuesto] plan §4.5

/** Seconds between the first shots of consecutive TELEOP bursts. */
export function cycleTimes(shots: Shot[], burstGapMs = DEFAULT_BURST_GAP_MS): number[] {
  const times = shots.filter((s) => s.phase === 'teleop').map((s) => s.t).sort((a, b) => a - b);
  const burstStarts: number[] = [];
  let last = -Infinity;
  for (const t of times) {
    if (t - last >= burstGapMs) burstStarts.push(t);
    last = t;
  }
  const out: number[] = [];
  for (let i = 1; i < burstStarts.length; i++) out.push(Math.round((burstStarts[i] - burstStarts[i - 1]) / 100) / 10);
  return out;
}

/** Recomputes the shot-derived counters and cycle times from the shot log. */
export function applyShots(r: MatchRecord, burstGapMs = DEFAULT_BURST_GAP_MS): MatchRecord {
  const of = (phase: ShotPhase) => r.shots.filter((s) => s.phase === phase);
  const made = (list: Shot[], piece: 'pollen' | 'nectar') => list.filter((s) => s.made && s.piece === piece).length;
  const auto = of('auto');
  const tele = of('teleop');
  return {
    ...r,
    auto_shots_attempted: auto.length,
    auto_pollen_in_cell: made(auto, 'pollen'),
    auto_nectar_in_cell: made(auto, 'nectar'),
    teleop_shots_attempted: tele.length,
    teleop_pollen_in_cell: made(tele, 'pollen'),
    teleop_nectar_in_cell: made(tele, 'nectar'),
    teleop_cycle_times_s: cycleTimes(r.shots, burstGapMs),
  };
}

/** Removes the newest shot of one phase. */
export function undoLastShot(shots: Shot[], phase: ShotPhase): Shot[] {
  let idx = -1;
  shots.forEach((s, i) => {
    if (s.phase === phase && (idx === -1 || s.t >= shots[idx].t)) idx = i;
  });
  return idx === -1 ? shots : shots.filter((_, i) => i !== idx);
}
