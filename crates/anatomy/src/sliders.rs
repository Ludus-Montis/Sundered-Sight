//! A body's sliders (Decisions 0184-10, 0184-12, 0184-13): each a multiplier on its plan's
//! defaults, 1 being de Leva's realistic body, within a range the plan gives.

/// A slider, by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[expect(
    missing_docs,
    reason = "each is named for what it scales (Decision 0184-10)"
)]
pub enum Slider {
    ShoulderWidth,
    HipWidth,
    WaistWidth,
    WaistHeight,
    LegLength,
    KneeHeight,
    ArmLength,
    ChestDepth,
    ChestSize,
    ChestSpread,
    ChestHeight,
    ChestProjection,
    BellySize,
    BellyHeight,
    SeatSize,
    SeatWidth,
    SeatProjection,
    UpperBack,
    ArmMuscle,
    ArmFat,
    LegMuscle,
    LegFat,
    /// What a body's muscle gives in strength, adding no size or mass (Decision 0184-13).
    MuscleQuality,
}

/// What a slider scales on a part or element. `Length`, `Width`, `Depth` and `Spread` change
/// its shape alone; `Size`, `Muscle` and `Fat` change its mass too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dimension {
    /// Its length, along the way it runs.
    Length,
    /// Its width.
    Width,
    /// Its depth.
    Depth,
    /// How far its joint sits to the side of its parent's.
    Spread,
    /// Every dimension, and its mass as their product.
    Size,
    /// Its muscle: mass, and the size that holds it.
    Muscle,
    /// Its fat: mass, and the size that holds it.
    Fat,
}

/// A slider scaling one dimension of a part or element: by 1 + weight × (value − 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderUse {
    /// Which slider.
    pub slider: Slider,
    /// What it scales.
    pub dimension: Dimension,
    /// How strongly: 1 follows the slider, 0 ignores it.
    pub weight: f64,
}

/// A slider's range in a plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SliderRange {
    /// Which slider.
    pub slider: Slider,
    /// Its least value.
    pub low: f64,
    /// Its greatest value.
    pub high: f64,
}
