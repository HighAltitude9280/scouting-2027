use scouting_core::analysis::TeamSummary;
use scouting_core::ftcscout::SeasonOpr;
use scouting_core::tiers::*;

fn team(n: u32, opr: Option<f64>, scouted: usize, epa: Option<f64>) -> TeamSummary {
    TeamSummary {
        team_number: n,
        name: String::new(),
        event_opr: None,
        season_opr: opr.map(|tot| SeasonOpr { tot, auto: 0.0, dc: 0.0, eg: 0.0, world_rank: None }),
        scouted,
        epa,
        floor: None,
        ceiling: None,
        auto_epa: None,
        accuracy: None,
        cycle_median: None,
        reliability: None,
    }
}

#[test]
fn ten_teams_split_into_1_s_3_a_3_b_and_3_c_by_place() {
    let v: Vec<TeamSummary> = (1..=10).map(|i| team(i, Some(f64::from(i) * 10.0), 0, None)).collect();
    let t = tiers(&v);
    let letters: String = t.iter().map(|x| x.1.letter()).collect();
    assert_eq!(letters, "SAAABBBCCC");
    assert_eq!(t[0].0, 10, "best OPR first");
}

#[test]
fn epa_replaces_opr_only_with_two_scouted_matches_and_teams_without_data_are_left_out() {
    let v = vec![team(1, Some(10.0), 2, Some(50.0)), team(2, Some(40.0), 1, Some(99.0)), team(3, None, 0, None)];
    assert_eq!(tier_score(&v[0]), Some(50.0));
    assert_eq!(tier_score(&v[1]), Some(40.0), "one match is not enough");
    let t = tiers(&v);
    assert_eq!(t.iter().map(|x| x.0).collect::<Vec<_>>(), vec![1, 2]);
}
