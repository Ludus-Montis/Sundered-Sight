use form::PlaceForm;

use crate::BeliefLocation;

#[derive(Clone, Debug, PartialEq)]
pub enum BeliefContent {
    Presence { location: BeliefLocation },
    Place(PlaceForm),
}
