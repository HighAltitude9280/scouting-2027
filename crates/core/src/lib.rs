//! Domain logic of the HighAltitude (FTC 26333) scouting app.
//!
//! Field keys and point values come from `esquema.json`, the single source shared with the
//! paper template. Every module here is pure (no browser, no clock): callers pass ids and time.

pub mod analysis;
pub mod board;
pub mod codec;
pub mod csv;
pub mod ftcscout;
pub mod picklist;
pub mod qr;
pub mod records;
pub mod schema;
pub mod score;
pub mod shots;
pub mod sync;
pub mod tiers;
pub mod validate;

pub use records::{Alliance, Card, FlowerOwned, MatchRecord, Piece, PitRecord, RobotStatus, Shot, ShotPhase};
