//! Conservative entity culling using only public Horizon host reads.

use mod_api::{Camera, ClipBlock, ClipFluid, ClientHost, EntityRef, LevelRef};
use crate::core::distance_squared;

const DISTANCE_LIMIT_SQ: f64 = 128.0 * 128.0;
const MIN_OCCLUSION_DISTANCE_SQ: f64 = 4.0;

fn bounds_corners(bounds: [[f64; 3]; 2]) -> [[f64; 3]; 8] {
    let min = bounds[0];
    let max = bounds[1];
    let mut corners = [[0.0; 3]; 8];
    let mut index = 0;
    for x in 0..2 {
        for y in 0..2 {
            for z in 0..2 {
                corners[index] = [
                    if x == 0 { min[0] } else { max[0] },
                    if y == 0 { min[1] } else { max[1] },
                    if z == 0 { min[2] } else { max[2] },
                ];
                index += 1;
            }
        }
    }
    corners
}

/// Project all eight corners. If every corner is beyond the same NDC plane,
/// the convex box cannot intersect the frustum. Incomplete projections are
/// ignored rather than risking a visible entity disappearing.
fn outside_projected_frustum_with<F>(bounds: [[f64; 3]; 2], mut project: F) -> bool
where
    F: FnMut([f64; 3]) -> Option<[f32; 3]>,
{
    if !bounds.iter().flatten().all(|value| value.is_finite()) {
        return false;
    }
    let corners = bounds_corners(bounds);
    let mut projected = [[0.0; 3]; 8];
    for (corner, output) in corners.iter().zip(projected.iter_mut()) {
        let Some(point) = project(*corner) else {
            return false;
        };
        if !point.iter().all(|value| value.is_finite()) {
            return false;
        }
        *output = point;
    }
    let inside = |point: &[f32; 3]| {
        point[0] >= -1.0 && point[0] <= 1.0 && point[1] >= -1.0 && point[1] <= 1.0
    };
    if projected.iter().any(inside) {
        return false;
    }
    projected.iter().all(|point| point[0] < -1.0)
        || projected.iter().all(|point| point[0] > 1.0)
        || projected.iter().all(|point| point[1] < -1.0)
        || projected.iter().all(|point| point[1] > 1.0)
}

fn outside_projected_frustum(host: &dyn ClientHost, bounds: [[f64; 3]; 2]) -> bool {
    outside_projected_frustum_with(bounds, |corner| host.project(corner))
}

fn ray_blocked(host: &dyn ClientHost, level: LevelRef, from: [f64; 3], to: [f64; 3]) -> bool {
    match host.level_clip(level, from, to, ClipBlock::Collider, ClipFluid::None) {
        // A miss, a world-border hit, or a ray starting inside a block does
        // not establish that the entity is hidden. None means unavailable;
        // both cases deliberately fail open.
        Some(hit) => !hit.miss && !hit.world_border && !hit.inside,
        None => false,
    }
}

fn all_rays_blocked<F>(targets: &[[f64; 3]], mut blocked: F) -> bool
where
    F: FnMut([f64; 3]) -> bool,
{
    targets.iter().all(|&target| blocked(target))
}

/// Require the center/eye rays and then every bounding-box corner to be
/// blocked. A clear or unavailable ray always leaves the entity drawn. The
/// two stages avoid spending corner rays on entities that are already visible.
fn occluded(host: &dyn ClientHost, entity: EntityRef, camera: &Camera) -> bool {
    let Some(position) = host.entity_position(entity) else {
        return false;
    };
    if distance_squared(camera.position, position) < MIN_OCCLUSION_DISTANCE_SQ {
        return false;
    }
    let Some(level) = host.level(camera.dimension.as_str()) else {
        return false;
    };
    let Some(bounds) = host.entity_bounding_box(entity) else {
        return false;
    };
    if !bounds.iter().flatten().all(|value| value.is_finite()) {
        return false;
    }
    let center = [
        (bounds[0][0] + bounds[1][0]) * 0.5,
        (bounds[0][1] + bounds[1][1]) * 0.5,
        (bounds[0][2] + bounds[1][2]) * 0.5,
    ];
    let Some(eye) = host.entity_eye_position(entity) else {
        return false;
    };
    let initial = [center, eye];
    if !all_rays_blocked(&initial, |target| {
        ray_blocked(host, level, camera.position, target)
    }) {
        return false;
    }
    let corners = bounds_corners(bounds);
    all_rays_blocked(&corners, |target| {
        ray_blocked(host, level, camera.position, target)
    })
}

pub fn should_cull(
    host: &dyn ClientHost,
    entity: EntityRef,
    camera: &Camera,
    frustum: bool,
    occlusion: bool,
    distance: bool,
) -> bool {
    if !camera.position.iter().all(|value| value.is_finite()) {
        return false;
    }
    let Some(position) = host.entity_position(entity) else {
        return false;
    };
    if !position.iter().all(|value| value.is_finite()) {
        return false;
    }
    if distance && distance_squared(camera.position, position) > DISTANCE_LIMIT_SQ {
        return true;
    }
    if frustum {
        if let Some(bounds) = host.entity_bounding_box(entity) {
            if outside_projected_frustum(host, bounds) {
                return true;
            }
        }
    }
    if occlusion && occluded(host, entity, camera) {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_limit_is_squared() {
        assert!(DISTANCE_LIMIT_SQ > 16_000.0);
        assert!(MIN_OCCLUSION_DISTANCE_SQ > 0.0);
    }

    #[test]
    fn projection_failure_is_fail_open() {
        let bounds = [[0.0; 3], [1.0; 3]];
        assert!(!outside_projected_frustum_with(bounds, |_| None));
    }

    #[test]
    fn a_single_visible_corner_prevents_frustum_culling() {
        let bounds = [[0.0; 3], [1.0; 3]];
        let outside = outside_projected_frustum_with(bounds, |corner| {
            Some(if corner[0] == 0.0 { [2.0, 0.0, 0.0] } else { [0.0, 0.0, 0.0] })
        });
        assert!(!outside);
    }

    #[test]
    fn any_clear_ray_prevents_occlusion_culling() {
        let targets = [[0.0; 3], [1.0; 3]];
        assert!(!all_rays_blocked(&targets, |target| target[0] == 0.0));
        assert!(all_rays_blocked(&targets, |_| true));
    }
}
