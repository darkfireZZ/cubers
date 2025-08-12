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
    symmetry: Arc<[u8]>,
    representant: Arc<[u32]>,
}

impl FlipsliceSymmetryReductionTable {
    pub fn new() -> Self {
        let mut class: Arc<[u16]> = Arc::from(vec![INVALID; NUM_FLIPSLICE_POSITIONS]);
        let class_table = Arc::get_mut(&mut class).expect("no other references");

        let mut symmetry: Arc<[u8]> = Arc::from(vec![0; NUM_FLIPSLICE_POSITIONS]);
        let symmetry_table = Arc::get_mut(&mut symmetry).expect("no other references");

        let mut representant: Arc<[u32]> = Arc::from(vec![0; NUM_FLIPSLICE_SYMMETRY_CLASSES]);
        let representant_table = Arc::get_mut(&mut representant).expect("no other references");

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut class_idx = 0;
        let mut edges = Edges::IDENTITY;
        for e_edge_permutation in 0..index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1 {
            edges.set_e_edge_permutation_index(
                e_edge_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
            );
            for edge_orientation in 0..rubiks3x3x3::NUM_EDGE_ORIENTATIONS {
                let idx =
                    e_edge_permutation * rubiks3x3x3::NUM_EDGE_ORIENTATIONS + edge_orientation;
                if class_table[idx] != INVALID {
                    continue;
                }

                edges.orientation = Orientation::from_index(edge_orientation);

                class_table[idx] = class_idx as u16;
                symmetry_table[idx] = 0;
                representant_table[class_idx] = idx as u32;
                for (sym_idx, sym) in d4h_subgroup.iter().enumerate() {
                    let conj_cube = {
                        let sym_cube = Rubiks3x3x3::from_symmetry(*sym).edges;
                        let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                        sym_cube_inv * edges * sym_cube
                    };
                    let new_idx = {
                        let new_e_edge_permutation = conj_cube.get_e_edge_permutation_index()
                            / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                        let new_edge_orientation = conj_cube.orientation.to_index();
                        new_e_edge_permutation * rubiks3x3x3::NUM_EDGE_ORIENTATIONS
                            + new_edge_orientation
                    };
                    if class_table[new_idx] == INVALID {
                        class_table[new_idx] = class_idx as u16;
                        symmetry_table[new_idx] = sym_idx as u8;
                    }
                }
                class_idx += 1;
            }
        }

        Self {
            class,
            symmetry,
            representant,
        }
    }

    pub(crate) fn symmetry_class(&self, flipslice_idx: usize) -> usize {
        debug_assert!(flipslice_idx < NUM_FLIPSLICE_POSITIONS);
        self.class[flipslice_idx] as usize
    }

    pub(crate) fn d4h_symmetry_index(&self, flipslice_idx: usize) -> u8 {
        debug_assert!(flipslice_idx < NUM_FLIPSLICE_POSITIONS);
        self.symmetry[flipslice_idx]
    }

    pub(crate) fn representant(&self, symmetry_class: usize) -> usize {
        debug_assert!(symmetry_class < NUM_FLIPSLICE_SYMMETRY_CLASSES);
        self.representant[symmetry_class] as usize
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
