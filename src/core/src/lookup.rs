//! Precomputed voxel-neighbour tables; no per-face table construction is needed.

pub const FACE_OFFSETS: [[i32; 3]; 6] = [
    [-1, 0, 0],
    [1, 0, 0],
    [0, -1, 0],
    [0, 1, 0],
    [0, 0, -1],
    [0, 0, 1],
];

pub const FACE_AXES: [u8; 6] = [0, 0, 1, 1, 2, 2];
pub const FACE_DIRECTIONS: [i8; 6] = [-1, 1, -1, 1, -1, 1];

pub const fn face_offset(face: usize) -> Option<[i32; 3]> {
    if face < 6 { Some(FACE_OFFSETS[face]) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_has_six_opposite_faces() {
        for face in 0..6 {
            let offset = face_offset(face).unwrap();
            let opposite = face_offset(face ^ 1).unwrap();
            assert_eq!(offset[0] + opposite[0], 0);
            assert_eq!(offset[1] + opposite[1], 0);
            assert_eq!(offset[2] + opposite[2], 0);
        }
        assert!(face_offset(6).is_none());
    }
}
