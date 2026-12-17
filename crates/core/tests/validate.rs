mod common;
use scouting_core::records::{new_match_record, Alliance, Card, RobotStatus};
use scouting_core::validate::{is_complete, missing_required};
use scouting_core::MatchRecord;

fn filled() -> MatchRecord {
    MatchRecord {
        match_label: "Q3".into(),
        alliance: Some(Alliance::Red),
        team_number: Some(26333),
        auto_start_tile: Some("C2".into()),
        auto_leave: Some(false),
        robot_status: Some(RobotStatus::Operational),
        card: Some(Card::None),
        driver_skill: Some(3),
        ..common::base("id")
    }
}

#[test]
fn lists_every_required_match_field_of_a_new_record_by_spanish_label() {
    let missing = missing_required(&new_match_record("MXTOQ", "", "id".into(), 0.0));
    assert_eq!(
        missing,
        ["Match", "Alianza", "Equipo", "Scout", "Casilla de inicio", "LEAVE (se despegó del muro)", "Estatus del robot", "Tarjeta", "Habilidad del piloto (1–5)"]
    );
}

#[test]
fn empty_when_all_required_fields_are_set() {
    assert!(missing_required(&filled()).is_empty());
    assert!(is_complete(&filled()));
}

#[test]
fn false_is_a_valid_answer_for_a_required_yes_no_field() {
    assert!(missing_required(&MatchRecord { auto_leave: Some(false), ..filled() }).is_empty());
}

#[test]
fn rejects_whitespace_only_text_and_out_of_range_values() {
    assert_eq!(missing_required(&MatchRecord { scout_name: "  ".into(), ..filled() }), ["Scout"]);
    assert_eq!(missing_required(&MatchRecord { driver_skill: Some(7), ..filled() }), ["Habilidad del piloto (1–5)"]);
    assert_eq!(missing_required(&MatchRecord { auto_start_tile: Some("G9".into()), ..filled() }), ["Casilla de inicio"]);
}

#[test]
fn a_no_show_only_needs_the_header_and_status() {
    let r = MatchRecord { robot_status: Some(RobotStatus::NoShow), auto_start_tile: None, auto_leave: None, card: None, driver_skill: None, ..filled() };
    assert!(missing_required(&r).is_empty());
}
