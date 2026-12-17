import schema from './esquema.json';
import type { MatchRecord } from './types';

/** Point values from Competition Manual TU13, Table 10-2 (via esquema.json). */
export const POINTS = schema.points;

/** Share of one TIP credited to each ball the robot put in the CELL (decision 12 of the plan). */
export const POINTS_PER_CELL_BALL = POINTS.hive_tip / POINTS.balls_per_tip_assumed;

export interface PhasePoints {
  auto: number;
  teleop: number;
  endgame: number;
  total: number;
}

const yes = (b: boolean | null) => (b ? 1 : 0);

/** Estimated points this robot contributed in one match. */
export function robotPoints(r: MatchRecord): PhasePoints {
  if (r.robot_status === 'no_show') return { auto: 0, teleop: 0, endgame: 0, total: 0 };
  const auto =
    POINTS.leave_auto * yes(r.auto_leave) +
    POINTS.park_auto * yes(r.auto_park) +
    POINTS_PER_CELL_BALL * (r.auto_pollen_in_cell + r.auto_nectar_in_cell);
  const teleop =
    POINTS_PER_CELL_BALL * (r.teleop_pollen_in_cell + r.teleop_nectar_in_cell) +
    POINTS.ball_in_garden * r.teleop_garden_balls;
  const flowerBalls = r.end_flower_owned === 'yes' ? r.end_flower_pollen + r.end_flower_nectar : 0;
  const endgame =
    POINTS.park_teleop * yes(r.end_park) +
    POINTS.ball_in_owned_flower * flowerBalls +
    POINTS.bottom_nectar_bonus * yes(r.end_bottom_nectar_bonus);
  return { auto, teleop, endgame, total: auto + teleop + endgame };
}
