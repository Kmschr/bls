//! Read and write [Blockland](https://blockland.us) `.bls` save files.
//!
//! The crate parses a whole save into an owned [`Save`] value: its description,
//! 64-color set, and a list of [`Brick`]s. Each brick carries its base
//! attributes plus any attached extra data — owner, name tag, [`Item`] spawns,
//! [`Light`]s, [`Emitter`]s, [`Vehicle`]s and [`Event`]s. Unrecognized `+-`
//! lines are preserved verbatim so a read/write round-trip stays lossless.
//!
//! Blockland stores saves as Windows-1252 text with CRLF line endings; this
//! crate handles that transparently and exposes normal Rust `String`s.
//!
//! # Example
//!
//! ```no_run
//! let save = bls::Save::from_path("House.bls")?;
//! for brick in &save.bricks {
//!     println!("{} at {:?}", brick.name, brick.position);
//!     for event in brick.events() {
//!         println!("  {} -> {}", event.input, event.output);
//!     }
//! }
//! # Ok::<(), bls::Error>(())
//! ```
//!
//! This crate has zero dependencies.

mod brick;
mod color;
mod cp1252;
mod error;
mod escape;
mod read;
mod save;
mod write;

pub use brick::{Brick, BrickExtras, Emitter, Event, Item, Light, Named, Vehicle};
pub use color::Color;
pub use error::{Error, Result};
pub use save::Save;
