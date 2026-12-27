//! How the animals and the people of the land live: what each eats and what
//! eats it, when it is awake, whom it goes with, what it fears, how it hunts
//! or gets away. See `docs/habits.md`.
//!
//! - `guild.rs`: the **guilds**, which are the ways of making a living; who
//!   takes whom follows from guild and weight.
//! - `table.rs`: one row for each creature, and nothing in it that can be
//!   reckoned.
//! - `needs.rs`: what is reckoned: food, water, sleep, speed and the ground
//!   it ranges over, from weight, blood and the pull of its world.
//! - `day.rs`: how it goes through its days by all of that.
//! - `arms.rs` and `fight.rs`: what people hunt with, and how a blow is dealt.
//!
//! Senses are those of `sea/senses.rs`, the six doors; on land the air takes
//! the place of the water, and carries an odour downwind.

pub mod arms;
pub mod day;
pub mod fight;
pub mod guild;
pub mod needs;
pub mod table;

pub use guild::{Food, Guild};
pub use needs::Needs;
pub use table::{Creature, Life};
