//! Small, allocation-free math types shared by the algorithms.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, other: Self) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn normalized(self) -> Option<Self> {
        let length_sq = self.dot(self);
        if !length_sq.is_finite() || length_sq <= f64::EPSILON {
            return None;
        }
        let inverse = length_sq.sqrt().recip();
        Some(Self::new(self.x * inverse, self.y * inverse, self.z * inverse))
    }
}

/// Squared distance avoids a square root in the common culling and sorting paths.
#[inline]
pub fn distance_squared(a: [f64; 3], b: [f64; 3]) -> f64 {
    let x = a[0] - b[0];
    let y = a[1] - b[1];
    let z = a[2] - b[2];
    x * x + y * y + z * z
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aabb {
    pub min: [f64; 3],
    pub max: [f64; 3],
}

impl Aabb {
    pub fn new(min: [f64; 3], max: [f64; 3]) -> Self {
        Self {
            min: [min[0].min(max[0]), min[1].min(max[1]), min[2].min(max[2])],
            max: [min[0].max(max[0]), min[1].max(max[1]), min[2].max(max[2])],
        }
    }

    pub fn corners(self) -> [[f64; 3]; 8] {
        let mut result = [[0.0; 3]; 8];
        let mut index = 0;
        for x in 0..2 {
            for y in 0..2 {
                for z in 0..2 {
                    result[index] = [
                        if x == 0 { self.min[0] } else { self.max[0] },
                        if y == 0 { self.min[1] } else { self.max[1] },
                        if z == 0 { self.min[2] } else { self.max[2] },
                    ];
                    index += 1;
                }
            }
        }
        result
    }

    pub fn center(self) -> [f64; 3] {
        [
            (self.min[0] + self.max[0]) * 0.5,
            (self.min[1] + self.max[1]) * 0.5,
            (self.min[2] + self.max[2]) * 0.5,
        ]
    }

    pub fn is_finite(self) -> bool {
        self.min.iter().chain(self.max.iter()).all(|v| v.is_finite())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub distance: f64,
}

impl Plane {
    /// `normal.dot(point) + distance = 0`.
    pub fn normalized(self) -> Option<Self> {
        let normal = self.normal.normalized()?;
        let length = self.normal.dot(self.normal).sqrt();
        Some(Self { normal, distance: self.distance / length })
    }

    pub fn signed_distance(self, point: [f64; 3]) -> f64 {
        self.normal.x * point[0] + self.normal.y * point[1] + self.normal.z * point[2]
            + self.distance
    }
}

/// Six planes of a convex view frustum.  The test is conservative: an AABB is
/// rejected only when every corner is outside the same plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frustum {
    pub planes: [Plane; 6],
}

impl Frustum {
    pub fn new(planes: [Plane; 6]) -> Option<Self> {
        let mut normalized = [Plane { normal: Vec3::ZERO, distance: 0.0 }; 6];
        for (out, plane) in normalized.iter_mut().zip(planes) {
            *out = plane.normalized()?;
        }
        Some(Self { planes: normalized })
    }

    /// Extract planes from a column-major clip matrix (OpenGL-style -1..1 depth).
    /// Reversed-Z engines should use `new` with their own near/far planes instead.
    pub fn from_view_projection(m: [f32; 16]) -> Option<Self> {
        let at = |row: usize, column: usize| f64::from(m[column * 4 + row]);
        let row = |r: usize| [at(r, 0), at(r, 1), at(r, 2), at(r, 3)];
        let r0 = row(0);
        let r1 = row(1);
        let r2 = row(2);
        let r3 = row(3);
        let make = |a: [f64; 4], b: [f64; 4], sign: f64| {
            Plane {
                normal: Vec3::new(a[0] + sign * b[0], a[1] + sign * b[1], a[2] + sign * b[2]),
                distance: a[3] + sign * b[3],
            }
        };
        Self::new([
            make(r3, r0, 1.0),
            make(r3, r0, -1.0),
            make(r3, r1, 1.0),
            make(r3, r1, -1.0),
            make(r3, r2, 1.0),
            make(r3, r2, -1.0),
        ])
    }

    pub fn intersects(self, bounds: Aabb) -> bool {
        if !bounds.is_finite() {
            return false;
        }
        let corners = bounds.corners();
        for plane in self.planes {
            let mut all_outside = true;
            for corner in corners {
                if plane.signed_distance(corner) >= 0.0 {
                    all_outside = false;
                    break;
                }
            }
            if all_outside {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squared_distance_does_not_need_a_square_root() {
        assert_eq!(distance_squared([1.0, 2.0, 3.0], [4.0, 6.0, 3.0]), 25.0);
    }

    #[test]
    fn aabb_corners_cover_all_eight_positions() {
        let box_ = Aabb::new([0.0, 1.0, 2.0], [2.0, 3.0, 4.0]);
        let corners = box_.corners();
        assert_eq!(corners.len(), 8);
        assert!(corners.contains(&[0.0, 1.0, 2.0]));
        assert!(corners.contains(&[2.0, 3.0, 4.0]));
        assert_eq!(box_.center(), [1.0, 2.0, 3.0]);
    }

    #[test]
    fn identity_clip_matrix_keeps_the_unit_box() {
        let frustum = Frustum::from_view_projection([
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ]).unwrap();
        assert!(frustum.intersects(Aabb::new([-0.5; 3], [0.5; 3])));
        assert!(!frustum.intersects(Aabb::new([2.0; 3], [3.0; 3])));
    }
}
