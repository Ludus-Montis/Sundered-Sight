use crate::{EntryIndex, Feature};

/// The distinct sets of features a sense made out in one volume (Decision 0110-1). Entry 0
/// is always nothing made out; equal sets share one entry, so lookalikes share an index by
/// construction. Each sample names an entry rather than carrying features of its own.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    /// Each entry's features, indexed by `EntryIndex`; entry 0 is empty.
    entries: Vec<Vec<Feature>>,
}

/// Why a palette can't take another entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteError {
    /// It already holds as many entries as an index can number (65,536).
    Full,
}

impl Palette {
    /// A palette with only nothing made out.
    pub fn new() -> Palette {
        Palette {
            entries: vec![Vec::new()],
        }
    }

    /// The entry holding exactly `features`, added if it is new; nothing made out for none.
    ///
    /// Cost: linear in the palette's entries, which are few: a region holds a handful of
    /// distinct looks.
    ///
    /// # Errors
    /// - [`PaletteError::Full`] if the entry is new and the palette has no index left.
    pub fn entry_for(&mut self, features: &[Feature]) -> Result<EntryIndex, PaletteError> {
        // Numbered as they are searched: a palette never holds more than 65,536 entries, so
        // every entry it has comes with its index.
        let numbered = self.entries.iter().zip(0..=u16::MAX);
        if let Some((_, index)) = numbered
            .into_iter()
            .find(|(entry, _)| entry.as_slice() == features)
        {
            return Ok(EntryIndex(index));
        }
        let index = u16::try_from(self.entries.len()).map_err(|_| PaletteError::Full)?;
        self.entries.push(features.to_vec());
        Ok(EntryIndex(index))
    }

    /// Every entry's features, in index order, nothing made out first.
    pub fn entries(&self) -> impl Iterator<Item = &[Feature]> {
        self.entries.iter().map(Vec::as_slice)
    }

    /// The features of entry `seen`, or `None` if this palette has no such entry.
    pub fn features(&self, seen: EntryIndex) -> Option<&[Feature]> {
        self.entries.get(usize::from(seen.0)).map(Vec::as_slice)
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "palette.tests.rs"]
mod tests;
