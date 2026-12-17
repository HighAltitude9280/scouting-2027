// FTCScout public REST API (CORS verified 16-dic for highaltitude9280.github.io).
const API = 'https://api.ftcscout.org/rest/v1/';

export interface Opr {
  tot: number;
  auto: number;
  dc: number;
}

export interface EventTeam {
  teamNumber: number;
  name: string;
  eventOpr: Opr | null;
  seasonOpr: (Opr & { eg: number; worldRank: number | null }) | null;
}

export interface EventMatch {
  label: string;
  level: string;
  order: number;
  scheduledStartTime: string | null;
  played: boolean;
  red: number[];
  blue: number[];
  redScore: number | null;
  blueScore: number | null;
}

export interface EventData {
  code: string;
  name: string;
  fetchedAt: string;
  source: 'live' | 'snapshot' | 'cache';
  teams: EventTeam[];
  matches: EventMatch[];
}

/* eslint-disable @typescript-eslint/no-explicit-any */
type Json = any;

export function matchLabel(m: { tournamentLevel: string; id: number; series: number }): string {
  return m.tournamentLevel === 'Quals' ? `Q${m.id}` : `P${m.series}`;
}

export function parseMatches(raw: Json[]): EventMatch[] {
  return raw
    .map((m) => {
      const side = (a: string) =>
        (m.teams ?? [])
          .filter((t: Json) => t.alliance === a)
          .sort((x: Json, y: Json) => String(x.station).localeCompare(String(y.station)))
          .map((t: Json) => t.teamNumber as number);
      return {
        label: matchLabel(m),
        level: m.tournamentLevel,
        order: m.tournamentLevel === 'Quals' ? m.id : 100_000 + m.series,
        scheduledStartTime: m.scheduledStartTime ?? null,
        played: Boolean(m.hasBeenPlayed),
        red: side('Red'),
        blue: side('Blue'),
        redScore: m.scores?.red?.totalPoints ?? null,
        blueScore: m.scores?.blue?.totalPoints ?? null,
      };
    })
    .sort((a, b) => a.order - b.order);
}

function eventOpr(stats: Json): Opr | null {
  const o = stats?.opr;
  return o ? { tot: o.totalPointsNp, auto: o.autoPoints, dc: o.dcPoints } : null;
}

function seasonOpr(qs: Json): EventTeam['seasonOpr'] {
  if (!qs?.tot) return null;
  return { tot: qs.tot.value, auto: qs.auto?.value ?? 0, dc: qs.dc?.value ?? 0, eg: qs.eg?.value ?? 0, worldRank: qs.tot.rank ?? null };
}

/** Parses the snapshot bundled at build time (public/snapshot/<EVENT>.json). */
export function parseSnapshot(s: Json): EventData {
  return {
    code: s.event.code,
    name: s.event.name,
    fetchedAt: s.fetchedAt,
    source: 'snapshot',
    teams: s.teams.map((t: Json) => ({ teamNumber: t.teamNumber, name: t.name, eventOpr: eventOpr(t.stats), seasonOpr: seasonOpr(t.quickStats) })),
    matches: parseMatches(s.matches ?? []),
  };
}

/** Fetches the event live from FTCScout. Throws if the event itself cannot be read. */
export async function fetchEvent(
  code: string,
  season: number,
  fetchFn: typeof fetch = fetch,
  now: () => string = () => new Date().toISOString(),
): Promise<EventData> {
  const get = async (path: string): Promise<Json | null> => {
    const res = await fetchFn(API + path);
    if (!res.ok) {
      if (res.status === 404) return null;
      throw new Error(`FTCScout ${res.status} en ${path}`);
    }
    return res.json();
  };
  const [ev, teams, matches] = await Promise.all([
    get(`events/${season}/${code}`),
    get(`events/${season}/${code}/teams`),
    get(`events/${season}/${code}/matches`),
  ]);
  if (!ev || !teams) throw new Error(`FTCScout no tiene el evento ${code}`);
  const detailed = await Promise.all(
    (teams as Json[]).map(async (t) => {
      const [info, qs] = await Promise.all([
        get(`teams/${t.teamNumber}`).catch(() => null),
        get(`teams/${t.teamNumber}/quick-stats?season=${season}`).catch(() => null),
      ]);
      return { teamNumber: t.teamNumber, name: info?.name ?? '', eventOpr: eventOpr(t.stats), seasonOpr: seasonOpr(qs) };
    }),
  );
  return {
    code,
    name: ev.name ?? code,
    fetchedAt: now(),
    source: 'live',
    teams: detailed.sort((a, b) => a.teamNumber - b.teamNumber),
    matches: parseMatches(matches ?? []),
  };
}
