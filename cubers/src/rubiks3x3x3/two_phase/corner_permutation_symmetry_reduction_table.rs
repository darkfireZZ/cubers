use {
    crate::{
        groups::{CubeSymmetry, Permutation},
        rubiks3x3x3::{self, Corners, Rubiks3x3x3},
    },
    std::sync::Arc,
};

pub const NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES: usize = 2768;

const INVALID: u16 = u16::MAX;

#[derive(Clone, Debug)]
pub struct CornerPermutationSymmetryReductionTable {
    class: Arc<[u16]>,
    symmetry: Arc<[u8]>,
    representant: Arc<[u16]>,
}

impl CornerPermutationSymmetryReductionTable {
    pub fn new() -> Self {
        let mut class: Arc<[u16]> = Arc::from(vec![INVALID; rubiks3x3x3::NUM_CORNER_PERMUTATIONS]);
        let class_table = Arc::get_mut(&mut class).expect("no other references");

        let mut symmetry: Arc<[u8]> = Arc::from(vec![0; rubiks3x3x3::NUM_CORNER_PERMUTATIONS]);
        let symmetry_table = Arc::get_mut(&mut symmetry).expect("no other references");

        let mut representant: Arc<[u16]> =
            Arc::from(vec![0; NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES]);
        let representant_table = Arc::get_mut(&mut representant).expect("no other references");

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut class_idx = 0;
        let mut corners = Corners::IDENTITY;
        for corner_permutation in 0..rubiks3x3x3::NUM_CORNER_PERMUTATIONS {
            if class_table[corner_permutation] != INVALID {
                continue;
            }

            corners.permutation = Permutation::from_index(corner_permutation);

            class_table[corner_permutation] = class_idx as u16;
            symmetry_table[corner_permutation] = 0;
            representant_table[class_idx] = corner_permutation as u16;
            for (sym_idx, sym) in d4h_subgroup.iter().enumerate() {
                let sym_cube = Rubiks3x3x3::from_symmetry(*sym).corners;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).corners;
                let conj_cube = sym_cube_inv * corners * sym_cube;
                let new_corner_permutation = conj_cube.permutation.to_index();
                if class_table[new_corner_permutation] == INVALID {
                    class_table[new_corner_permutation] = class_idx as u16;
                    symmetry_table[new_corner_permutation] = sym_idx as u8;
                }
            }
            class_idx += 1;
        }

        Self {
            class,
            symmetry,
            representant,
        }
    }

    pub(crate) fn symmetry_class(&self, corner_permutation: u16) -> u16 {
        debug_assert!((corner_permutation as usize) < rubiks3x3x3::NUM_CORNER_PERMUTATIONS);
        self.class[corner_permutation as usize]
    }

    pub(crate) fn d4h_symmetry_index(&self, corner_permutation: u16) -> u8 {
        debug_assert!((corner_permutation as usize) < rubiks3x3x3::NUM_CORNER_PERMUTATIONS);
        self.symmetry[corner_permutation as usize]
    }

    pub(crate) fn representant(&self, symmetry_class: u16) -> u16 {
        debug_assert!((symmetry_class as usize) < NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES);
        self.representant[symmetry_class as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// This is a very crude test, but it ensures that there are no arithmetic errors and that no
    /// debug assertions are triggered.
    #[test]
    fn init_corner_permutation_symmetry_reduction_table() {
        CornerPermutationSymmetryReductionTable::new();
    }
}
