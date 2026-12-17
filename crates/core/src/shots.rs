//! Live shot log: derived counters and TELEOP cycle times.

use crate::records::{MatchRecord, Piece, Shot, ShotPhase};

/// `[supuesto]` plan §4.5: shots closer than this belong to one burst.
pub const DEFAULT_BURST_GAP_MS: f64 = 3000.0;

/// Seconds between the first shots of consecutive TELEOP bursts, rounded to 0.1 s.
pub fn cycle_times(shots: &[Shot], burst_gap_ms: f64) -> Vec<f64> {
    let mut times: Vec<f64> = shots.iter().filter(|s| s.phase == ShotPhase::Teleop).map(|s| s.t).collect();
    times.sort_by(f64::total_cmp);
    let mut starts = Vec::new();
    let mut last = f64::NEG_INFINITY;
    for t in times {
        if t - last >= burst_gap_ms {
            starts.push(t);
        }
        last = t;
    }
    starts.windows(2).map(|w| ((w[1] - w[0]) / 100.0).round() / 10.0).collect()
}

/// Recomputes the shot-derived counters and cycle times from the shot log.
pub fn apply_shots(r: &MatchRecord, burst_gap_ms: f64) -> MatchRecord {
    let count = |phase: ShotPhase, piece: Option<Piece>| {
        r.shots
            .iter()
            .filter(|s| s.phase == phase && (piece.is_none() || (s.made && s.piece == piece)))
            .count() as u32
    };
    MatchRecord {
        auto_shots_attempted: count(ShotPhase::Auto, None),
        auto_pollen_in_cell: count(ShotPhase::Auto, Some(Piece::Pollen)),
        auto_nectar_in_cell: count(ShotPhase::Auto, Some(Piece::Nectar)),
        teleop_shots_attempted: count(ShotPhase::Teleop, None),
        teleop_pollen_in_cell: count(ShotPhase::Teleop, Some(Piece::Pollen)),
        teleop_nectar_in_cell: count(ShotPhase::Teleop, Some(Piece::Nectar)),
        teleop_cycle_times_s: cycle_times(&r.shots, burst_gap_ms),
        ..r.clone()
    }
}

/// Removes the newest shot of one phase (the last one when two share a time).
pub fn undo_last_shot(shots: &[Shot], phase: ShotPhase) -> Vec<Shot> {
    let mut idx: Option<usize> = None;
    for (i, s) in shots.iter().enumerate() {
        if s.phase == phase && idx.is_none_or(|j| s.t >= shots[j].t) {
            idx = Some(i);
        }
    }
    match idx {
        None => shots.to_vec(),
        Some(k) => shots.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, s)| s.clone()).collect(),
    }
}
