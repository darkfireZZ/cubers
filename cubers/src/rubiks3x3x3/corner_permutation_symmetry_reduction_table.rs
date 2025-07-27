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
    symmetry: Arc<[CubeSymmetry]>,
    representant: Arc<[u32]>,
}

impl CornerPermutationSymmetryReductionTable {
    pub fn new() -> Self {
        let mut class = Arc::new_uninit_slice(rubiks3x3x3::NUM_CORNER_PERMUTATIONS);
        let class_table = Arc::get_mut(&mut class).expect("no other references");
        for i in 0..rubiks3x3x3::NUM_CORNER_PERMUTATIONS {
            class_table[i].write(0);
        }
        let mut class = unsafe { class.assume_init() };
        let class_table = Arc::get_mut(&mut class).expect("no other references");

        let mut symmetry = Arc::new_uninit_slice(rubiks3x3x3::NUM_CORNER_PERMUTATIONS);
        let symmetry_table = Arc::get_mut(&mut symmetry).expect("no other references");

        let mut representant = Arc::new_uninit_slice(NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES);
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
            symmetry_table[corner_permutation].write(CubeSymmetry::IDENTITY);
            representant_table[class_idx].write(corner_permutation as u32);
            for sym in &d4h_subgroup {
                let sym_cube = Rubiks3x3x3::from_symmetry(*sym).corners;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).corners;
                let conj_cube = sym_cube_inv * corners * sym_cube;
                let new_corner_permutation = conj_cube.permutation.to_index();
                if class_table[new_corner_permutation] == INVALID {
                    class_table[new_corner_permutation] = class_idx as u16;
                    symmetry_table[new_corner_permutation].write(*sym);
                }
            }
            class_idx += 1;
        }

        Self {
            class,
            symmetry: unsafe { symmetry.assume_init() },
            representant: unsafe { representant.assume_init() },
        }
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
