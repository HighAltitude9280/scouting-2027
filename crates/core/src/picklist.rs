//! Alliance-selection picklist: one per event, shared like the board.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Tag {
    #[default]
    None,
    Top,
    Pick,
    Avoid,
}

impl Tag {
    pub const ALL: [Tag; 4] = [Tag::None, Tag::Top, Tag::Pick, Tag::Avoid];
    pub fn label(self) -> &'static str {
        match self {
            Tag::None => "—",
            Tag::Top => "TOP",
            Tag::Pick => "PICK",
            Tag::Avoid => "EVITAR",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub team: u32,
    #[serde(default)]
    pub tag: Tag,
    /// Already chosen by some alliance.
    #[serde(default)]
    pub picked: bool,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Picklist {
    pub event_code: String,
    pub entries: Vec<Entry>,
    pub updated_at: String,
}

impl Picklist {
    /// Starts from the given order (e.g. by OPR) and keeps teams already ranked.
    pub fn with_teams(mut self, teams: &[u32]) -> Picklist {
        for t in teams {
            if !self.entries.iter().any(|e| e.team == *t) {
                self.entries.push(Entry { team: *t, tag: Tag::None, picked: false, note: String::new() });
            }
        }
        self
    }

    /// Moves a team `delta` places (negative = up), clamped to the list.
    pub fn shift(&mut self, team: u32, delta: i32) {
        if let Some(i) = self.entries.iter().position(|e| e.team == team) {
            let j = (i as i32 + delta).clamp(0, self.entries.len() as i32 - 1) as usize;
            let e = self.entries.remove(i);
            self.entries.insert(j, e);
        }
    }

    pub fn entry_mut(&mut self, team: u32) -> Option<&mut Entry> {
        self.entries.iter_mut().find(|e| e.team == team)
    }

    /// Rank among the teams not picked yet (1-based), for the live draft.
    pub fn available_rank(&self, team: u32) -> Option<usize> {
        self.entries.iter().filter(|e| !e.picked && e.tag != Tag::Avoid).position(|e| e.team == team).map(|i| i + 1)
    }
}
