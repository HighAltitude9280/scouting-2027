// Record shapes. Field keys mirror esquema.json (shared with the paper template).

export type Alliance = 'red' | 'blue';
export type RobotStatus = 'operational' | 'partial_failure' | 'disconnected' | 'no_show';
export type Card = 'none' | 'yellow' | 'red';
export type FlowerOwned = 'yes' | 'no' | 'unknown';
export type Piece = 'pollen' | 'nectar';
export type ShotPhase = 'auto' | 'teleop';

/** One launch toward the CELL, tapped live by the scout. */
export interface Shot {
  t: number; // ms since epoch
  phase: ShotPhase;
  made: boolean;
  piece: Piece | null; // null for a miss
}

export interface MatchRecord {
  schema_version: number;
  record_id: string;
  event_code: string;
  match_label: string;
  alliance: Alliance | null;
  team_number: number | null;
  scout_name: string;
  auto_start_tile: string | null;
  auto_leave: boolean | null;
  auto_shots_attempted: number;
  auto_pollen_in_cell: number;
  auto_nectar_in_cell: number;
  auto_tips_closed: number;
  auto_park: boolean | null;
  teleop_shots_attempted: number;
  teleop_pollen_in_cell: number;
  teleop_nectar_in_cell: number;
  teleop_tips_closed: number;
  teleop_tip_ball_counts: number[];
  teleop_cycle_times_s: number[];
  teleop_garden_balls: number;
  teleop_defense: boolean | null;
  end_flower_pollen: number;
  end_flower_nectar: number;
  end_flower_owned: FlowerOwned | null;
  end_bottom_nectar_bonus: boolean | null;
  end_park: boolean | null;
  robot_status: RobotStatus | null;
  minor_fouls: number;
  major_fouls: number;
  card: Card | null;
  driver_skill: number | null;
  notes: string;
  // App-only fields (not in the CSV).
  shots: Shot[];
  created_at: string;
  updated_at: string;
}

export interface PitRecord {
  schema_version: number;
  event_code: string;
  team_number: number | null;
  team_name: string;
  scout_name: string;
  drivetrain: string | null;
  weight_lb: number | null;
  intake: string | null;
  capacity: number | null;
  hive_mechanism: string | null;
  shooter_type: string | null;
  flower_mechanism: string;
  auto_routines: string;
  auto_preferred_tile: string | null;
  auto_points_estimate: number | null;
  sensors: string[];
  preferred_role: string | null;
  driver_practice: string | null;
  notes: string;
  photo_files: string[];
  // App-only: photos as data URLs, keyed by file name.
  photos: Record<string, string>;
  updated_at: string;
}

export function pitKey(p: Pick<PitRecord, 'event_code' | 'team_number'>): string {
  return `${p.event_code}-${p.team_number}`;
}
