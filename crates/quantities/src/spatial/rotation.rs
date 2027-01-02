use super::{Angle, Direction, WorldDisplacement};
use crate::numeric::finite;

/// A turn in space (spec 0184, 4.2): a unit quaternion, kept unit by every constructor, so
/// turning keeps lengths however often turns are composed. Its trigonometry goes through
/// `libm`, the same on every platform (Decision 0184-4).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rotation {
    w: f64,
    x: f64,
    y: f64,
    z: f64,
}

impl Rotation {
    /// No turn.
    pub const IDENTITY: Rotation = Rotation {
        w: 1.0,
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// A turn of `angle` about `axis`, by the right hand: a positive angle about up turns east
    /// towards north.
    pub fn about(axis: Direction, angle: Angle) -> Rotation {
        let half = angle.radians() / 2.0;
        let (sin, cos) = (libm::sin(half), libm::cos(half));
        Self::normalised(cos, axis.x() * sin, axis.y() * sin, axis.z() * sin)
    }

    /// This turn, then `after`.
    #[must_use]
    pub fn then(self, after: Rotation) -> Rotation {
        after.compose(self)
    }

    /// The turn that undoes this one.
    #[must_use]
    pub fn inverse(self) -> Rotation {
        Self {
            w: self.w,
            x: -self.x,
            y: -self.y,
            z: -self.z,
        }
    }

    /// `displacement` turned by this turn: its length kept.
    pub fn apply(self, displacement: WorldDisplacement) -> WorldDisplacement {
        let v = [
            displacement.x_metres(),
            displacement.y_metres(),
            displacement.z_metres(),
        ];
        let q = [self.x, self.y, self.z];
        let t = cross(q, v).map(|part| 2.0 * part);
        let ([vx, vy, vz], [tx, ty, tz], [ux, uy, uz]) = (v, t, cross(q, t));
        let part = |v: f64, t: f64, u: f64| finite(v + self.w * t + u);
        // Each part is clamped finite, so the displacement needs no check.
        WorldDisplacement::new(part(vx, tx, ux), part(vy, ty, uy), part(vz, tz, uz))
    }

    /// How far apart this turn and `other` are: the angle of the turn from one to the other,
    /// from 0 to half a turn, the same measured either way.
    pub fn angle_to(self, other: Rotation) -> Angle {
        let between = self.inverse().then(other);
        // atan2, not acos of the dot product, keeps small angles precise.
        Angle::clamped(2.0 * libm::atan2(between.sideways(), between.w.abs()))
    }

    /// The turn `share` of the way from this one to `other`, the short way round: this one at 0,
    /// `other` at 1, the share held to that range.
    #[must_use]
    pub fn towards(self, other: Rotation, share: f64) -> Rotation {
        let share = if share.is_nan() {
            0.0
        } else {
            share.clamp(0.0, 1.0)
        };
        let mut between = self.inverse().then(other);
        if between.w < 0.0 {
            between = Self::normalised(-between.w, -between.x, -between.y, -between.z);
        }
        let sideways = between.sideways();
        // A turn between them of 2e-16 or less is no turn: dividing by its sine below would
        // lose all precision, and dropping it moves nothing measurably.
        if sideways <= f64::EPSILON {
            return self;
        }
        let angle = 2.0 * libm::atan2(sideways, between.w);
        let half = angle * share / 2.0;
        let scale = libm::sin(half) / sideways;
        let part = Self::normalised(
            libm::cos(half),
            between.x * scale,
            between.y * scale,
            between.z * scale,
        );
        // `between` is measured in the world's frame (other = between after self), so the part
        // of it follows this turn.
        self.then(part)
    }

    /// The length of the quaternion's vector part: the sine of half the turn.
    fn sideways(self) -> f64 {
        libm::sqrt(self.x * self.x + self.y * self.y + self.z * self.z)
    }

    /// The quaternion product self ⊗ `first`: `first`, then this.
    fn compose(self, first: Rotation) -> Rotation {
        let (a, b) = (self, first);
        Self::normalised(
            a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
            a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
            a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
            a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        )
    }

    /// A unit quaternion from four parts, scaled to length one; no turn if they have no
    /// length or aren't finite, which parts from unit quaternions never are.
    fn normalised(w: f64, x: f64, y: f64, z: f64) -> Rotation {
        let length = libm::sqrt(w * w + x * x + y * y + z * z);
        if length.is_finite() && length > f64::MIN_POSITIVE {
            Self {
                w: w / length,
                x: x / length,
                y: y / length,
                z: z / length,
            }
        } else {
            Self::IDENTITY
        }
    }
}

/// The cross product a × b.
fn cross([ax, ay, az]: [f64; 3], [bx, by, bz]: [f64; 3]) -> [f64; 3] {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}
