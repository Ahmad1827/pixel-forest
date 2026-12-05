//! Pixel Forest: walk forever through a sunlit pixel pine forest.
//!
//! The game core (world, lighting, sprites, walker, effects, frame composition)
//! has no window or GPU dependency; `main.rs` draws what `Game::compose` returns.

pub mod canvas;
pub mod chapter;
pub mod demo;
pub mod fx;
pub mod hints;
pub mod lighting;
pub mod palette;
pub mod player;
pub mod pyrand;
pub mod render;
pub mod sound;
pub mod sprites;
pub mod swing;
pub mod wood;
pub mod world;
