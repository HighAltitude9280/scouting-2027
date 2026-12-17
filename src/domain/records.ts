import schema from './esquema.json';
import type { MatchRecord, PitRecord } from './types';

export const SCHEMA_VERSION: number = schema.schema_version;

export function newId(): string {
  return crypto.randomUUID();
}

export function newMatchRecord(
  init: { event_code: string; scout_name: string },
  makeId: () => string = newId,
  now: () => number = Date.now,
): MatchRecord {
  const ts = new Date(now()).toISOString();
  return {
    schema_version: SCHEMA_VERSION,
    record_id: makeId(),
    event_code: init.event_code,
    match_label: '',
    alliance: null,
    team_number: null,
    scout_name: init.scout_name,
    auto_start_tile: null,
    auto_leave: null,
    auto_shots_attempted: 0,
    auto_pollen_in_cell: 0,
    auto_nectar_in_cell: 0,
    auto_tips_closed: 0,
    auto_park: null,
    teleop_shots_attempted: 0,
    teleop_pollen_in_cell: 0,
    teleop_nectar_in_cell: 0,
    teleop_tips_closed: 0,
    teleop_tip_ball_counts: [],
    teleop_cycle_times_s: [],
    teleop_garden_balls: 0,
    teleop_defense: null,
    end_flower_pollen: 0,
    end_flower_nectar: 0,
    end_flower_owned: null,
    end_bottom_nectar_bonus: null,
    end_park: null,
    robot_status: null,
    minor_fouls: 0,
    major_fouls: 0,
    card: null,
    driver_skill: null,
    notes: '',
    shots: [],
    created_at: ts,
    updated_at: ts,
  };
}

export function newPitRecord(init: { event_code: string; scout_name: string }, now: () => number = Date.now): PitRecord {
  return {
    schema_version: SCHEMA_VERSION,
    event_code: init.event_code,
    team_number: null,
    team_name: '',
    scout_name: init.scout_name,
    drivetrain: null,
    weight_lb: null,
    intake: null,
    capacity: null,
    hive_mechanism: null,
    shooter_type: null,
    flower_mechanism: '',
    auto_routines: '',
    auto_preferred_tile: null,
    auto_points_estimate: null,
    sensors: [],
    preferred_role: null,
    driver_practice: null,
    notes: '',
    photo_files: [],
    photos: {},
    updated_at: new Date(now()).toISOString(),
  };
}

export const TILE_RE = /^[A-F][1-6]$/;
