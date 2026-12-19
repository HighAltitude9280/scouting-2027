use scouting_core::board::*;
use scouting_core::picklist::*;

fn op(id: &str, at: f64, device: &str, phase: Phase, action: Action) -> Op {
    Op { id: id.into(), board: "MXTOQ:Q1".into(), phase, at, device: device.into(), action }
}

#[test]
fn trace_moves_the_robot_to_the_end_of_its_path() {
    let ops = vec![
        op("a", 1.0, "d1", Phase::Auto, Action::Place { team: 26333, at: [0.2, 0.9] }),
        op("b", 2.0, "d1", Phase::Auto, Action::Trace { team: 26333, points: vec![[0.2, 0.9], [0.3, 0.6], [0.5, 0.5]] }),
    ];
    let b = fold(&ops).phase(Phase::Auto);
    assert_eq!(b.robots[&26333], [0.5, 0.5]);
    assert_eq!(b.paths.len(), 1);
    assert!(fold(&ops).phase(Phase::Teleop).robots.is_empty(), "each phase is its own board");
}

#[test]
fn a_new_op_is_stamped_after_every_op_already_seen() {
    let seen = vec![
        op("a", 100.0, "d1", Phase::Auto, Action::Cell { side: Side::Red, up: false }),
        op("b", 100.0, "d2", Phase::Auto, Action::Cell { side: Side::Red, up: true }),
    ];
    assert!(stamp_after(100.0, &seen) > 100.0, "same millisecond as the newest op: still after it");
    assert!(stamp_after(40.0, &seen) > 100.0, "a clock behind the ops still lands after them");
    assert_eq!(stamp_after(250.0, &seen), 250.0, "a clock ahead keeps its own time");
    assert_eq!(stamp_after(7.0, &[]), 7.0);
}

#[test]
fn three_taps_in_the_same_millisecond_keep_their_order() {
    // Random ids sort the other way round; the stamps must still put the last tap last.
    let mut ops = Vec::new();
    for (id, up) in [("z", false), ("y", false), ("a", true)] {
        let at = stamp_after(100.0, &ops);
        ops.push(op(id, at, "d1", Phase::Auto, Action::Cell { side: Side::Red, up }));
    }
    assert!(fold(&ops).phase(Phase::Auto).red_up, "the newest tap wins");
}

#[test]
fn the_same_ops_in_any_arrival_order_give_the_same_board() {
    let mut ops = vec![
        op("x", 5.0, "d2", Phase::Auto, Action::Stroke { side: Side::Blue, points: vec![[0.1, 0.1], [0.2, 0.2]] }),
        op("a", 1.0, "d1", Phase::Auto, Action::Place { team: 1, at: [0.5, 0.5] }),
        op("b", 3.0, "d1", Phase::Auto, Action::Place { team: 1, at: [0.7, 0.7] }),
        op("c", 3.0, "d2", Phase::Auto, Action::Cell { side: Side::Red, up: false }),
    ];
    let one = fold(&ops);
    ops.reverse();
    assert_eq!(fold(&ops), one);
    assert_eq!(one.phase(Phase::Auto).robots[&1], [0.7, 0.7]);
    assert!(!one.phase(Phase::Auto).red_up && one.phase(Phase::Auto).blue_up);
}

#[test]
fn undo_and_redo_only_touch_this_devices_last_op_in_the_phase() {
    let mut ops = vec![
        op("a", 1.0, "me", Phase::Auto, Action::Stroke { side: Side::Red, points: vec![[0.0, 0.0], [1.0, 1.0]] }),
        op("b", 2.0, "other", Phase::Auto, Action::Stroke { side: Side::Blue, points: vec![[0.0, 1.0], [1.0, 0.0]] }),
    ];
    assert_eq!(undo_target(&ops, Phase::Auto, "me").as_deref(), Some("a"));
    ops.push(op("u1", 3.0, "me", Phase::Auto, Action::Undo { target: "a".into() }));
    let b = fold(&ops).phase(Phase::Auto);
    assert_eq!(b.strokes.len(), 1);
    assert_eq!(b.strokes[0].0, Side::Blue, "the other scout's stroke stays");
    assert_eq!(undo_target(&ops, Phase::Auto, "me"), None);
    assert_eq!(redo_target(&ops, Phase::Auto, "me").as_deref(), Some("a"));
    ops.push(op("r1", 4.0, "me", Phase::Auto, Action::Redo { target: "a".into() }));
    assert_eq!(fold(&ops).phase(Phase::Auto).strokes.len(), 2);
    assert_eq!(redo_target(&ops, Phase::Auto, "me"), None);
}

#[test]
fn a_new_drawing_after_undo_clears_redo() {
    let ops = vec![
        op("a", 1.0, "me", Phase::Teleop, Action::Place { team: 1, at: [0.1, 0.1] }),
        op("u", 2.0, "me", Phase::Teleop, Action::Undo { target: "a".into() }),
        op("b", 3.0, "me", Phase::Teleop, Action::Place { team: 2, at: [0.2, 0.2] }),
    ];
    assert_eq!(redo_target(&ops, Phase::Teleop, "me"), None);
}

#[test]
fn erase_keeps_robots_reset_clears_everything_and_tray_removes_one_robot() {
    let base = vec![
        op("a", 1.0, "d", Phase::Endgame, Action::Place { team: 1, at: [0.1, 0.1] }),
        op("b", 2.0, "d", Phase::Endgame, Action::Trace { team: 2, points: vec![[0.3, 0.3], [0.4, 0.4]] }),
        op("c", 3.0, "d", Phase::Endgame, Action::Stroke { side: Side::Red, points: vec![[0.0, 0.0], [0.1, 0.0]] }),
    ];
    let mut erase = base.clone();
    erase.push(op("e", 4.0, "d", Phase::Endgame, Action::Erase));
    let b = fold(&erase).phase(Phase::Endgame);
    assert_eq!((b.robots.len(), b.paths.len(), b.strokes.len()), (2, 0, 0));

    let mut tray = base.clone();
    tray.push(op("t", 4.0, "d", Phase::Endgame, Action::Tray { team: 2 }));
    let b = fold(&tray).phase(Phase::Endgame);
    assert_eq!(b.robots.keys().copied().collect::<Vec<_>>(), [1]);
    assert!(b.paths.is_empty());

    let mut reset = base;
    reset.push(op("r", 4.0, "d", Phase::Endgame, Action::Reset));
    assert_eq!(fold(&reset).phase(Phase::Endgame), Board::default().phase(Phase::Endgame));
}

#[test]
fn ops_serialize_flat_with_a_type_tag() {
    let o = op("a", 1.0, "d", Phase::Auto, Action::Cell { side: Side::Blue, up: false });
    let v = serde_json::to_value(&o).unwrap();
    assert_eq!(v["type"], "cell");
    assert_eq!(v["side"], "blue");
    assert_eq!(v["phase"], "auto");
    assert_eq!(serde_json::from_value::<Op>(v).unwrap(), o);
    assert_eq!(board_key(" mxtoq", "q12 "), "MXTOQ:Q12");
}

#[test]
fn simplify_drops_close_points_but_keeps_the_end() {
    let pts: Vec<Pt> = (0..=100).map(|i| [i as f32 / 1000.0, 0.5]).collect();
    let s = simplify(&pts, 0.01);
    assert!(s.len() <= 12, "{}", s.len());
    assert_eq!(s.first(), Some(&[0.0, 0.5]));
    assert_eq!(s.last(), Some(&[0.1, 0.5]));
}

#[test]
fn start_tiles_map_to_the_field() {
    let near = |a: Pt, b: Pt| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    assert!(near(tile_center("A1").unwrap(), [1.0 / 12.0, 11.0 / 12.0]));
    assert!(near(tile_center("f6").unwrap(), [11.0 / 12.0, 1.0 / 12.0]));
    assert_eq!(tile_center("G1"), None);
    assert_eq!(tile_center("A7"), None);
}

#[test]
fn picklist_keeps_order_moves_and_tracks_the_draft() {
    let mut p = Picklist { event_code: "MXTOQ".into(), ..Default::default() }.with_teams(&[1, 2, 3, 4]);
    p.shift(3, -5);
    assert_eq!(p.entries.iter().map(|e| e.team).collect::<Vec<_>>(), [3, 1, 2, 4]);
    p.shift(3, 1);
    assert_eq!(p.entries.iter().map(|e| e.team).collect::<Vec<_>>(), [1, 3, 2, 4]);
    p.entry_mut(1).unwrap().picked = true;
    p.entry_mut(3).unwrap().tag = Tag::Avoid;
    assert_eq!(p.available_rank(2), Some(1));
    assert_eq!(p.available_rank(1), None);
    let p2 = p.clone().with_teams(&[4, 5]);
    assert_eq!(p2.entries.len(), 5, "new teams go to the end, known ones keep their place");
    let json = serde_json::to_value(&p2).unwrap();
    assert_eq!(serde_json::from_value::<Picklist>(json).unwrap(), p2);
}

fn plan(deadline_s: f32, park: &str) -> AllyPlan {
    AllyPlan { route: "playoffs".into(), deadline_s, park: park.into(), cell: "fondo".into() }
}

#[test]
fn the_latest_ally_card_wins_and_board_undo_does_not_touch_it() {
    let ops = vec![
        op("a", 1.0, "me", Phase::Auto, Action::Ally { plan: plan(20.0, "arriba") }),
        op("b", 2.0, "me", Phase::Auto, Action::Stroke { side: Side::Red, points: vec![[0.0, 0.0], [1.0, 1.0]] }),
        op("c", 3.0, "other", Phase::Auto, Action::Ally { plan: plan(15.0, "abajo") }),
    ];
    let b = fold(&ops);
    assert_eq!(b.ally, Some(plan(15.0, "abajo")));
    assert_eq!(undo_target(&ops, Phase::Auto, "me").as_deref(), Some("b"), "undo skips the ally card");
    assert_eq!(undo_target(&ops, Phase::Auto, "other"), None);
}

#[test]
fn an_ally_op_round_trips_through_json_and_an_old_op_still_parses() {
    let o = op("a", 1.0, "me", Phase::Auto, Action::Ally { plan: plan(12.5, "abajo") });
    let j = serde_json::to_value(&o).unwrap();
    assert_eq!(j["type"], "ally");
    assert_eq!(serde_json::from_value::<Op>(j).unwrap(), o);
    let old = serde_json::json!({"id":"x","board":"MXTOQ:Q1","phase":"auto","at":1.0,"device":"d","type":"erase"});
    assert!(serde_json::from_value::<Op>(old).is_ok());
}
