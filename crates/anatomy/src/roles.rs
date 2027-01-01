//! The biped's vocabulary (spec 0184, 4.2; Decisions 0184-9, 0184-12): its parts by role and its
//! surface elements by kind, which the gait and the values a body gives read. Other plans add
//! roles of their own (#186).

/// Which side of the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Side {
    /// The body's own left: west when it faces north.
    Left,
    /// The body's own right: east when it faces north.
    Right,
}

/// A part's role in the biped (Decision 0184-9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    /// The root: what the capsule carries.
    Pelvis,
    /// Between the pelvis and the chest.
    Abdomen,
    /// The chest's lower half.
    LowerChest,
    /// The chest's upper half, where the collarbones and neck hang.
    UpperChest,
    /// Between the upper chest and the head.
    Neck,
    /// The head, where the eyes are.
    Head,
    /// A collarbone, from the upper chest to the shoulder.
    Collarbone(Side),
    /// An upper arm.
    UpperArm(Side),
    /// A forearm.
    Forearm(Side),
    /// A hand.
    Hand(Side),
    /// A thigh.
    Thigh(Side),
    /// A shin: its joint is the knee.
    Shin(Side),
    /// A foot: its joint is the ankle.
    Foot(Side),
    /// A foot's toes.
    Toes(Side),
}

impl Role {
    /// Whether the part is the trunk's, the head's or a collarbone: what the capsule holds
    /// (spec 0184, 4.2 point 5).
    pub fn is_trunk(self) -> bool {
        matches!(
            self,
            Role::Pelvis
                | Role::Abdomen
                | Role::LowerChest
                | Role::UpperChest
                | Role::Neck
                | Role::Head
                | Role::Collarbone(_)
        )
    }

    /// Whether the part is a leg's, whose muscle pushes the body along (Decision 0184-13).
    pub(crate) fn is_leg(self) -> bool {
        matches!(
            self,
            Role::Thigh(_) | Role::Shin(_) | Role::Foot(_) | Role::Toes(_)
        )
    }
}

/// A surface element's kind (Decision 0184-12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ElementKind {
    /// Pectorals or breasts, on the upper chest.
    Chest(Side),
    /// The trapezius, on the upper chest behind.
    UpperBack,
    /// The belly, on the abdomen.
    Belly,
    /// The seat, on the pelvis.
    Seat(Side),
    /// The deltoid, on the upper arm.
    Shoulder(Side),
    /// The biceps, on the upper arm in front.
    UpperArm(Side),
    /// The forearm's flexors.
    Forearm(Side),
    /// The quadriceps.
    ThighFront(Side),
    /// The hamstrings and inner thigh.
    ThighBack(Side),
    /// The calf, behind the shin.
    Calf(Side),
}
