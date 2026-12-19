//! Strategy board: one per match, shared by the team.
//!
//! The board is a list of operations that only grows. Every device folds the
//! same operations in the same order (`at`, then `id`) and gets the same board,
//! so two scouts can draw at once and both strokes survive.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

/// Field coordinates are 0..1 on both axes; (0, 0) is the top-left corner
/// and the scoring table is at the bottom [supuesto, as the tile grid].
pub type Pt = [f32; 2];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    Auto,
    Teleop,
    Endgame,
}

impl Phase {
    pub const ALL: [Phase; 3] = [Phase::Auto, Phase::Teleop, Phase::Endgame];
    pub fn label(self) -> &'static str {
        match self {
            Phase::Auto => "Autónomo",
            Phase::Teleop => "Teleop",
            Phase::Endgame => "EndGame",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Phase::Auto => "auto",
            Phase::Teleop => "teleop",
            Phase::Endgame => "endgame",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Red,
    Blue,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    /// Puts a robot on the field, or moves it there without a path (Reubicar).
    Place { team: u32, at: Pt },
    /// Moves a robot along a path; the robot ends at the last point (Trazar).
    Trace { team: u32, points: Vec<Pt> },
    /// Free-hand stroke (Dibujar).
    Stroke { side: Side, points: Vec<Pt> },
    /// Sends a robot back to the tray (Bandeja).
    Tray { team: u32 },
    /// The CELL of one alliance up or down.
    Cell { side: Side, up: bool },
    /// Removes the strokes and paths of the phase; robots stay (Borrar).
    Erase,
    /// Back to an empty phase (Reiniciar).
    Reset,
    /// Undoes another operation; a second undo of the same op redoes it.
    Undo { target: String },
    Redo { target: String },
    /// Teams of the match when the schedule is not published yet.
    Teams { red: Vec<u32>, blue: Vec<u32> },
    /// What we ask our ally in this match (the ally card). The latest one wins.
    /// Older clients cannot parse it and skip it, so it is additive.
    Ally { plan: AllyPlan },
}

/// The ally card of one match: our AUTO route and what we ask the ally.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AllyPlan {
    /// Route id from `tarjeta-aliado.json`.
    pub route: String,
    /// The ally must TIP before this many seconds, else go park.
    pub deadline_s: f32,
    /// Where the ally parks: `arriba` or `abajo` of the LOADING ZONE.
    pub park: String,
    /// CELL the ally shoots at: `fondo` or `publico`.
    pub cell: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Op {
    pub id: String,
    /// Board key: `<event>:<match label>`.
    pub board: String,
    pub phase: Phase,
    /// Client time in ms; with `id`, the order every device agrees on.
    pub at: f64,
    pub device: String,
    #[serde(flatten)]
    pub action: Action,
}

impl Op {
    fn undoable(&self) -> bool {
        !matches!(self.action, Action::Undo { .. } | Action::Redo { .. } | Action::Teams { .. } | Action::Ally { .. })
    }
}

pub fn board_key(event: &str, match_label: &str) -> String {
    format!("{}:{}", event.trim().to_uppercase(), match_label.trim().to_uppercase())
}

#[derive(Debug, Clone, PartialEq)]
pub struct Path {
    pub team: u32,
    pub points: Vec<Pt>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct PhaseBoard {
    /// Robots on the field and where they are.
    pub robots: BTreeMap<u32, Pt>,
    pub paths: Vec<Path>,
    pub strokes: Vec<(Side, Vec<Pt>)>,
    pub red_up: bool,
    pub blue_up: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Board {
    pub phases: BTreeMap<Phase, PhaseBoard>,
    pub teams: Option<(Vec<u32>, Vec<u32>)>,
    pub ally: Option<AllyPlan>,
}

impl Board {
    pub fn phase(&self, p: Phase) -> PhaseBoard {
        self.phases.get(&p).cloned().unwrap_or_else(|| PhaseBoard { red_up: true, blue_up: true, ..Default::default() })
    }
}

/// Sorts ops into the order every device uses.
pub fn ordered(ops: &[Op]) -> Vec<&Op> {
    let mut v: Vec<&Op> = ops.iter().collect();
    v.sort_by(|a, b| a.at.total_cmp(&b.at).then_with(|| a.id.cmp(&b.id)));
    v
}

/// The time stamp for a new op: `now`, or just after the newest op already seen.
/// Two taps in the same millisecond would otherwise tie and be ordered by their
/// random ids, so the newest tap could lose.
pub fn stamp_after(now: f64, seen: &[Op]) -> f64 {
    let last = seen.iter().map(|o| o.at).fold(f64::NEG_INFINITY, f64::max);
    if now > last { now } else { last + 0.001 }
}

/// Ops that count after undo/redo.
fn effective(ops: &[&Op]) -> HashSet<String> {
    let mut undone: HashSet<String> = HashSet::new();
    for op in ops {
        match &op.action {
            Action::Undo { target } => {
                undone.insert(target.clone());
            }
            Action::Redo { target } => {
                undone.remove(target);
            }
            _ => {}
        }
    }
    ops.iter().filter(|o| !undone.contains(&o.id)).map(|o| o.id.clone()).collect()
}

/// Builds the board from its operations.
pub fn fold(ops: &[Op]) -> Board {
    let ops = ordered(ops);
    let live = effective(&ops);
    let mut board = Board::default();
    for op in ops.iter().filter(|o| live.contains(&o.id)) {
        if let Action::Teams { red, blue } = &op.action {
            board.teams = Some((red.clone(), blue.clone()));
            continue;
        }
        if let Action::Ally { plan } = &op.action {
            board.ally = Some(plan.clone());
            continue;
        }
        let ph = board.phases.entry(op.phase).or_insert_with(|| PhaseBoard { red_up: true, blue_up: true, ..Default::default() });
        match &op.action {
            Action::Place { team, at } => {
                ph.robots.insert(*team, *at);
            }
            Action::Trace { team, points } => {
                if let Some(last) = points.last() {
                    ph.robots.insert(*team, *last);
                    ph.paths.push(Path { team: *team, points: points.clone() });
                }
            }
            Action::Stroke { side, points } => ph.strokes.push((*side, points.clone())),
            Action::Tray { team } => {
                ph.robots.remove(team);
                ph.paths.retain(|p| p.team != *team);
            }
            Action::Cell { side: Side::Red, up } => ph.red_up = *up,
            Action::Cell { side: Side::Blue, up } => ph.blue_up = *up,
            Action::Erase => {
                ph.paths.clear();
                ph.strokes.clear();
            }
            Action::Reset => *ph = PhaseBoard { red_up: true, blue_up: true, ..Default::default() },
            Action::Undo { .. } | Action::Redo { .. } | Action::Teams { .. } | Action::Ally { .. } => {}
        }
    }
    board
}

/// The op this device would undo next in a phase: its latest one still in effect.
pub fn undo_target(ops: &[Op], phase: Phase, device: &str) -> Option<String> {
    let ord = ordered(ops);
    let live = effective(&ord);
    ord.iter().rev().find(|o| o.phase == phase && o.device == device && o.undoable() && live.contains(&o.id)).map(|o| o.id.clone())
}

/// The op this device would redo next: the target of its latest undo that is
/// still undone, as long as it has not drawn anything after that undo.
pub fn redo_target(ops: &[Op], phase: Phase, device: &str) -> Option<String> {
    let ord = ordered(ops);
    let live = effective(&ord);
    for o in ord.iter().rev().filter(|o| o.phase == phase && o.device == device) {
        match &o.action {
            Action::Undo { target } if !live.contains(target) => return Some(target.clone()),
            Action::Undo { .. } | Action::Redo { .. } => continue,
            _ => return None,
        }
    }
    None
}

/// Keeps a path light: drops points closer than `min` to the previous one
/// and rounds to 4 decimals (0.1 mm on a 3.6 m field).
pub fn simplify(points: &[Pt], min: f32) -> Vec<Pt> {
    let mut out: Vec<Pt> = Vec::with_capacity(points.len());
    for p in points {
        let p = [(p[0] * 1e4).round() / 1e4, (p[1] * 1e4).round() / 1e4];
        match out.last() {
            Some(q) if ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2)).sqrt() < min => {}
            _ => out.push(p),
        }
    }
    if let (Some(last), Some(end)) = (points.last(), out.last()) {
        let last = [(last[0] * 1e4).round() / 1e4, (last[1] * 1e4).round() / 1e4];
        if *end != last {
            out.push(last);
        }
    }
    out
}

/// Centre of a start tile like "C2" (columns A–F left to right, rows 1–6 from
/// the scoring table up) [supuesto, as the capture form].
pub fn tile_center(tile: &str) -> Option<Pt> {
    let mut chars = tile.trim().chars();
    let col = chars.next()?.to_ascii_uppercase();
    let row: u32 = chars.as_str().parse().ok()?;
    if !('A'..='F').contains(&col) || !(1..=6).contains(&row) {
        return None;
    }
    let c = (col as u32 - 'A' as u32) as f32;
    Some([(c + 0.5) / 6.0, 1.0 - (row as f32 - 0.5) / 6.0])
}
