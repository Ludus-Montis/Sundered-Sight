//! Motion types and calculations for simulated entities: speeds, velocities, accelerations,
//! masses, forces, impulses and turn rates.

mod acceleration;
mod acceleration_error;
mod force;
mod force_error;
mod impulse;
mod impulse_error;
mod mass;
mod mass_error;
mod speed;
mod speed_error;
mod turn_rate;
mod turn_rate_error;
mod velocity;
mod velocity_error;

pub use acceleration::Acceleration;
pub use acceleration_error::AccelerationError;
pub use force::Force;
pub use force_error::ForceError;
pub use impulse::Impulse;
pub use impulse_error::ImpulseError;
pub use mass::Mass;
pub use mass_error::MassError;
pub use speed::Speed;
pub use speed_error::SpeedError;
pub use turn_rate::TurnRate;
pub use turn_rate_error::TurnRateError;
pub use velocity::Velocity;
pub use velocity_error::VelocityError;

use super::{
    spatial::WorldDistance,
    time::{SimDuration, TICKS_PER_SECOND},
};
