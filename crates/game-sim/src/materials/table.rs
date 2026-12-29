use std::collections::BTreeMap;

use super::{
    Appearance, AppearanceId, Material, MaterialEntry, MaterialId, MaterialsError,
    ids::{index, number},
};
use std::num::NonZeroU16;

/// The materials and appearances a world is made of (Decision 0021-3). Each entry has a
/// label for content and developers, never for the player. Ids follow the labels' order, so
/// the same content always gives the same ids.
#[derive(Debug, Clone, PartialEq)]
pub struct Materials {
    /// Each appearance's id, by label.
    appearance_labels: BTreeMap<String, AppearanceId>,
    /// The appearances, indexed by id.
    appearances: Vec<Appearance>,
    /// Each material's id, by label.
    material_labels: BTreeMap<String, MaterialId>,
    /// The materials' definitions, indexed by id.
    definitions: Vec<Material>,
}

impl Materials {
    /// Builds the table, issuing ids in label order.
    ///
    /// Cost: O(n log n) in the entries, once, to order the labels.
    ///
    /// # Errors
    /// - [`MaterialsError::DuplicateLabel`] if two appearances, or two materials, share a label.
    /// - [`MaterialsError::UnknownAppearance`] if a material names an appearance not listed.
    /// - [`MaterialsError::TooMany`] past 65,535 entries of one kind.
    pub fn new(
        appearances: Vec<(String, Appearance)>,
        materials: Vec<(String, MaterialEntry)>,
    ) -> Result<Materials, MaterialsError> {
        let (appearance_labels, appearances) = numbered(appearances, AppearanceId)?;
        let resolve = |(label, entry): (String, MaterialEntry)| {
            let appearance = appearance_labels.get(&entry.appearance).copied().ok_or(
                MaterialsError::UnknownAppearance {
                    material: label.clone(),
                    appearance: entry.appearance,
                },
            )?;
            Ok((
                label,
                Material {
                    hardness: entry.hardness,
                    texture: entry.texture,
                    appearance,
                },
            ))
        };
        let materials = materials
            .into_iter()
            .map(resolve)
            .collect::<Result<Vec<_>, MaterialsError>>()?;
        let (material_labels, definitions) = numbered(materials, MaterialId)?;
        Ok(Materials {
            appearance_labels,
            appearances,
            material_labels,
            definitions,
        })
    }

    /// The material `id` names, or `None` if this table didn't issue it.
    pub fn material(&self, id: MaterialId) -> Option<Material> {
        self.definitions.get(index(id.0)).copied()
    }

    /// The appearance `id` names, or `None` if this table didn't issue it.
    pub fn appearance(&self, id: AppearanceId) -> Option<Appearance> {
        self.appearances.get(index(id.0)).copied()
    }

    /// The material labelled `label`, for content's references and for tests.
    pub fn material_named(&self, label: &str) -> Option<MaterialId> {
        self.material_labels.get(label).copied()
    }

    /// The appearance labelled `label`.
    pub fn appearance_named(&self, label: &str) -> Option<AppearanceId> {
        self.appearance_labels.get(label).copied()
    }
}

/// Orders `entries` by label and numbers them from 0: each label's id, and the values
/// indexed by id.
fn numbered<T, Id: Copy>(
    entries: Vec<(String, T)>,
    id: fn(NonZeroU16) -> Id,
) -> Result<(BTreeMap<String, Id>, Vec<T>), MaterialsError> {
    let mut by_label = BTreeMap::new();
    for (label, value) in entries {
        if by_label.contains_key(&label) {
            return Err(MaterialsError::DuplicateLabel(label));
        }
        by_label.insert(label, value);
    }
    let mut ids = BTreeMap::new();
    let mut values = Vec::with_capacity(by_label.len());
    for (index, (label, value)) in by_label.into_iter().enumerate() {
        let numbered = number(index).ok_or(MaterialsError::TooMany)?;
        ids.insert(label, id(numbered));
        values.push(value);
    }
    Ok((ids, values))
}

#[cfg(test)]
#[path = "table.tests.rs"]
mod tests;
