//! What things are made of, as data (Decisions 0021-3, 0094-1): a table of materials, each
//! with its true properties and the appearance it shares with its lookalikes. Only the
//! simulation and the senses read it; senses report features, never these values.

mod appearance;
mod fraction;
mod hardness;
mod ids;
mod material;
mod materials_error;
mod srgb_colour;
mod substance;
mod table;
#[cfg(test)]
pub(crate) mod test_table;

pub use appearance::Appearance;
pub use fraction::{Fraction, FractionError};
pub use hardness::{Hardness, HardnessError};
pub use ids::{AppearanceId, MaterialId};
pub use material::{Material, MaterialEntry};
pub use materials_error::MaterialsError;
pub use srgb_colour::SrgbColour;
pub use substance::Substance;
pub use table::Materials;
