//! Cascaded shadow-map split calculation.

pub fn logarithmic_csm_splits(near: f32, far: f32, cascades: usize, lambda: f32) -> Vec<f32> {
    if cascades == 0 || !near.is_finite() || !far.is_finite() || near <= 0.0 || far <= near {
        return Vec::new();
    }
    let ratio = far / near;
    let lambda = lambda.clamp(0.0, 1.0);
    (1..=cascades)
        .map(|index| {
            let t = index as f32 / cascades as f32;
            let logarithmic = near * ratio.powf(t);
            let uniform = near + (far - near) * t;
            logarithmic * (1.0 - lambda) + uniform * lambda
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_reach_far_plane() {
        let splits = logarithmic_csm_splits(0.1, 100.0, 4, 0.5);
        assert_eq!(splits.len(), 4);
        assert!((splits[3] - 100.0).abs() < 0.001);
    }

    #[test]
    fn invalid_ranges_are_empty() {
        assert!(logarithmic_csm_splits(0.0, 10.0, 4, 0.5).is_empty());
    }
}
