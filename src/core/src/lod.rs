//! Distance-based level-of-detail selection with hysteresis.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LodLevel {
    Full,
    Half,
    Quarter,
    Impostor,
}

#[derive(Clone, Copy, Debug)]
pub struct LodThresholds {
    pub half_distance: f64,
    pub quarter_distance: f64,
    pub impostor_distance: f64,
    pub hysteresis: f64,
}

impl Default for LodThresholds {
    fn default() -> Self {
        Self { half_distance: 32.0, quarter_distance: 64.0, impostor_distance: 128.0, hysteresis: 2.0 }
    }
}

pub fn lod_for_distance(distance_sq: f64, thresholds: LodThresholds) -> LodLevel {
    if distance_sq >= thresholds.impostor_distance * thresholds.impostor_distance {
        LodLevel::Impostor
    } else if distance_sq >= thresholds.quarter_distance * thresholds.quarter_distance {
        LodLevel::Quarter
    } else if distance_sq >= thresholds.half_distance * thresholds.half_distance {
        LodLevel::Half
    } else {
        LodLevel::Full
    }
}

#[derive(Clone, Copy, Debug)]
pub struct LodSelector {
    pub current: LodLevel,
}

impl Default for LodSelector {
    fn default() -> Self {
        Self { current: LodLevel::Full }
    }
}

impl LodSelector {
    /// Hysteresis prevents a chunk at a threshold from alternating LOD every frame.
    pub fn select(&mut self, distance_sq: f64, thresholds: LodThresholds) -> LodLevel {
        let desired = lod_for_distance(distance_sq, thresholds);
        let current_rank = rank(self.current);
        let desired_rank = rank(desired);
        if desired_rank > current_rank {
            let margin = thresholds.hysteresis * thresholds.hysteresis;
            let current_distance = match self.current {
                LodLevel::Full => thresholds.half_distance,
                LodLevel::Half => thresholds.quarter_distance,
                LodLevel::Quarter => thresholds.impostor_distance,
                LodLevel::Impostor => thresholds.impostor_distance,
            };
            if distance_sq + margin < current_distance * current_distance {
                self.current = desired;
            }
        } else if desired_rank < current_rank {
            self.current = desired;
        }
        self.current
    }
}

fn rank(level: LodLevel) -> u8 {
    match level {
        LodLevel::Full => 0,
        LodLevel::Half => 1,
        LodLevel::Quarter => 2,
        LodLevel::Impostor => 3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_distance_bands() {
        let t = LodThresholds::default();
        assert_eq!(lod_for_distance(1.0, t), LodLevel::Full);
        assert_eq!(lod_for_distance(40.0 * 40.0, t), LodLevel::Half);
        assert_eq!(lod_for_distance(70.0 * 70.0, t), LodLevel::Quarter);
        assert_eq!(lod_for_distance(200.0 * 200.0, t), LodLevel::Impostor);
    }
}
