use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

use crate::brick::Brick;
use crate::color::Color;
use crate::error::Result;
use crate::{read, write};

/// A parsed Blockland save file.
///
/// ```no_run
/// let save = bls::Save::from_path("House.bls")?;
/// println!("{} bricks", save.bricks.len());
/// for brick in &save.bricks {
///     if let Some(print) = &brick.print {
///         println!("print brick: {print}");
///     }
/// }
/// save.to_path("House_copy.bls")?;
/// # Ok::<(), bls::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Save {
    /// Free-text description, newline-separated. Empty means no description.
    pub description: String,
    /// The 64-slot colorset bricks index into via [`Brick::color_index`].
    pub colors: [Color; 64],
    /// The bricks in the save, in file order.
    pub bricks: Vec<Brick>,
}

impl Save {
    /// A new, empty save with an all-black colorset.
    pub fn new() -> Self {
        Save {
            description: String::new(),
            colors: [Color::BLACK; 64],
            bricks: Vec::new(),
        }
    }

    /// Read a save from any reader.
    pub fn read<R: Read>(reader: R) -> Result<Self> {
        read::read(BufReader::new(reader))
    }

    /// Read a save from a file path.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self> {
        Self::read(File::open(path)?)
    }

    /// Write this save to any writer.
    pub fn write<W: Write>(&self, writer: W) -> Result<()> {
        let mut w = BufWriter::new(writer);
        write::write(self, &mut w)?;
        w.flush()?;
        Ok(())
    }

    /// Write this save to a file path.
    pub fn to_path(&self, path: impl AsRef<Path>) -> Result<()> {
        self.write(File::create(path)?)
    }

    /// Iterate over every print name used in the save.
    pub fn prints(&self) -> impl Iterator<Item = &str> {
        self.bricks.iter().filter_map(|b| b.print.as_deref())
    }
}

impl Default for Save {
    fn default() -> Self {
        Save::new()
    }
}
