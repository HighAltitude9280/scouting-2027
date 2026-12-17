import { robotPoints } from './score';
import type { MatchRecord } from './types';
import type { EventData, Opr } from '../data/ftcscout';

export interface TeamSummary {
  teamNumber: number;
  name: string;
  eventOpr: Opr | null;
  seasonOpr: (Opr & { eg: number; worldRank: number | null }) | null;
  scouted: number;
  epa: number | null;
  floor: number | null;
  ceiling: number | null;
  autoEpa: number | null;
  accuracy: number | null; // made / attempted, AUTO + TELEOP
  cycleMedian: number | null; // seconds
  reliability: number | null; // share of scouted matches at 100 %
}

const mean = (xs: number[]) => (xs.length ? xs.reduce((a, b) => a + b, 0) / xs.length : null);

function median(xs: number[]): number | null {
  if (!xs.length) return null;
  const s = [...xs].sort((a, b) => a - b);
  const m = Math.floor(s.length / 2);
  return s.length % 2 ? s[m] : (s[m - 1] + s[m]) / 2;
}

/** One row per event team (plus scouted teams not on the list), FTCScout + our scouting. */
export function teamSummaries(records: MatchRecord[], event: EventData): TeamSummary[] {
  const mine = records.filter((r) => r.event_code === event.code && r.team_number != null);
  const numbers = [...event.teams.map((t) => t.teamNumber)];
  for (const r of mine) if (!numbers.includes(r.team_number!)) numbers.push(r.team_number!);
  return numbers.map((teamNumber) => {
    const t = event.teams.find((x) => x.teamNumber === teamNumber);
    const rs = mine.filter((r) => r.team_number === teamNumber);
    const pts = rs.map(robotPoints);
    const totals = pts.map((p) => p.total);
    const attempts = rs.reduce((a, r) => a + r.auto_shots_attempted + r.teleop_shots_attempted, 0);
    const made = rs.reduce((a, r) => a + r.auto_pollen_in_cell + r.auto_nectar_in_cell + r.teleop_pollen_in_cell + r.teleop_nectar_in_cell, 0);
    return {
      teamNumber,
      name: t?.name ?? '',
      eventOpr: t?.eventOpr ?? null,
      seasonOpr: t?.seasonOpr ?? null,
      scouted: rs.length,
      epa: mean(totals),
      floor: totals.length ? Math.min(...totals) : null,
      ceiling: totals.length ? Math.max(...totals) : null,
      autoEpa: mean(pts.map((p) => p.auto)),
      accuracy: attempts ? made / attempts : null,
      cycleMedian: median(rs.flatMap((r) => r.teleop_cycle_times_s)),
      reliability: rs.length ? rs.filter((r) => r.robot_status === 'operational').length / rs.length : null,
    };
  });
}

export interface NextMatch {
  label: string;
  scheduledStartTime: string | null;
  alliance: 'red' | 'blue';
  partners: number[];
  rivals: number[];
}

/** First unplayed match of a team in the schedule. */
export function nextMatchFor(teamNumber: number, event: EventData): NextMatch | null {
  for (const m of event.matches) {
    if (m.played) continue;
    const alliance = m.red.includes(teamNumber) ? 'red' : m.blue.includes(teamNumber) ? 'blue' : null;
    if (!alliance) continue;
    const own = alliance === 'red' ? m.red : m.blue;
    return {
      label: m.label,
      scheduledStartTime: m.scheduledStartTime,
      alliance,
      partners: own.filter((n) => n !== teamNumber),
      rivals: alliance === 'red' ? m.blue : m.red,
    };
  }
  return null;
}
