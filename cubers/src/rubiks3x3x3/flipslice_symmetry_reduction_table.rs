use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{self, Edges, Rubiks3x3x3, index_mappings},
    },
    std::sync::Arc,
};

pub const NUM_FLIPSLICE_POSITIONS: usize =
    rubiks3x3x3::NUM_EDGE_ORIENTATIONS * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1;
pub const NUM_FLIPSLICE_SYMMETRY_CLASSES: usize = 64430;

const INVALID: u16 = u16::MAX;

#[derive(Clone, Debug)]
pub struct FlipsliceSymmetryReductionTable {
    class: Arc<[u16]>,
    symmetry: Arc<[CubeSymmetry]>,
    representant: Arc<[u32]>,
}

impl FlipsliceSymmetryReductionTable {
    pub fn new() -> Self {
        let mut class = Arc::new_uninit_slice(NUM_FLIPSLICE_POSITIONS);
        let class_table = Arc::get_mut(&mut class).expect("no other references");
        for i in 0..NUM_FLIPSLICE_POSITIONS {
            class_table[i].write(0);
        }
        let mut class = unsafe { class.assume_init() };
        let class_table = Arc::get_mut(&mut class).expect("no other references");

        let mut symmetry = Arc::new_uninit_slice(NUM_FLIPSLICE_POSITIONS);
        let symmetry_table = Arc::get_mut(&mut symmetry).expect("no other references");

        let mut representant = Arc::new_uninit_slice(NUM_FLIPSLICE_SYMMETRY_CLASSES);
        let representant_table = Arc::get_mut(&mut representant).expect("no other references");

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut class_idx = 0;
        let mut edges = Edges::IDENTITY;
        for slice_idx in 0..index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1 {
            edges.set_e_slice_permutation_index(
                slice_idx * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
            );
            for flip_idx in 0..rubiks3x3x3::NUM_EDGE_ORIENTATIONS {
                let idx = slice_idx * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + flip_idx;
                if class_table[idx] != INVALID {
                    continue;
                }

                edges.orientation = Orientation::from_index(flip_idx);

                class_table[idx] = class_idx as u16;
                symmetry_table[idx].write(CubeSymmetry::IDENTITY);
                representant_table[class_idx].write(idx as u32);
                for sym in &d4h_subgroup {
                    let sym_cube = Rubiks3x3x3::from_symmetry(*sym).edges;
                    let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                    let conj_cube = sym_cube_inv * edges * sym_cube;
                    let new_slice_idx = conj_cube.get_e_slice_permutation_index() / 24;
                    let new_flip_idx = conj_cube.orientation.to_index();
                    let new_idx = new_slice_idx * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + new_flip_idx;
                    if class_table[new_idx] == INVALID {
                        class_table[new_idx] = class_idx as u16;
                        symmetry_table[new_idx].write(*sym);
                    }
                }
                class_idx += 1;
            }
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
    fn init_flipslice_symmetry_reduction_table() {
        FlipsliceSymmetryReductionTable::new();
    }
}
