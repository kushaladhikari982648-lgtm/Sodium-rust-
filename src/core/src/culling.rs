//! Conservative frustum and voxel line-of-sight culling helpers.

use crate::math::{Aabb, Frustum};

pub use crate::math::{distance_squared, Plane, Vec3};

/// Traverse the voxels crossed by a segment using a 3D DDA.  The starting
/// voxel is intentionally excluded: a camera inside a block must not make
/// every entity appear occluded.  `is_opaque` is called only for loaded cells.
pub fn segment_blocked<F>(from: [f64; 3], to: [f64; 3], mut is_opaque: F) -> bool
where
    F: FnMut([i32; 3]) -> bool,
{
    if !from.iter().chain(to.iter()).all(|v| v.is_finite()) {
        return false;
    }
    let delta = [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
    let mut cell = [from[0].floor() as i32, from[1].floor() as i32, from[2].floor() as i32];
    let end = [to[0].floor() as i32, to[1].floor() as i32, to[2].floor() as i32];
    if cell == end {
        return false;
    }
    let mut step = [0i32; 3];
    let mut t_delta = [f64::INFINITY; 3];
    let mut t_max = [f64::INFINITY; 3];
    for axis in 0..3 {
        if delta[axis] > 0.0 {
            step[axis] = 1;
            t_delta[axis] = 1.0 / delta[axis];
            t_max[axis] = ((cell[axis] as f64 + 1.0) - from[axis]) / delta[axis];
        } else if delta[axis] < 0.0 {
            step[axis] = -1;
            t_delta[axis] = -1.0 / delta[axis];
            t_max[axis] = (cell[axis] as f64 - from[axis]) / delta[axis];
        }
    }
    loop {
        let axis = (0..3).min_by(|a, b| t_max[*a].total_cmp(&t_max[*b])).unwrap();
        let t = t_max[axis];
        if !t.is_finite() || t > 1.0 {
            return false;
        }
        cell[axis] += step[axis];
        t_max[axis] += t_delta[axis];
        if cell == end {
            return false;
        }
        if is_opaque(cell) {
            return true;
        }
    }
}

/// A CPU reference for GPU Hi-Z/occlusion queries.  It is deliberately
/// conservative: unknown or unloaded cells never cause a cull.
pub fn line_of_sight<F>(from: [f64; 3], to: [f64; 3], is_opaque: F) -> bool
where
    F: FnMut([i32; 3]) -> bool,
{
    !segment_blocked(from, to, is_opaque)
}

pub fn aabb_outside_frustum(frustum: Frustum, bounds: Aabb) -> bool {
    !frustum.intersects(bounds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dda_detects_a_wall_between_points() {
        let blocked = segment_blocked([0.5, 0.5, 0.5], [4.5, 0.5, 0.5], |p| p == [2, 0, 0]);
        assert!(blocked);
    }

    #[test]
    fn dda_ignores_the_starting_cell() {
        let blocked = segment_blocked([0.5, 0.5, 0.5], [2.5, 0.5, 0.5], |p| p == [0, 0, 0]);
        assert!(!blocked);
    }

    #[test]
    fn clear_line_is_not_blocked() {
        assert!(!segment_blocked([0.5, 0.5, 0.5], [4.5, 0.5, 0.5], |_| false));
    }
}
