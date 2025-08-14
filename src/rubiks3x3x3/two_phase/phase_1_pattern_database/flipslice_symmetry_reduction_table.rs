use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{Edges, Rubiks3x3x3, index_mappings, two_phase},
        utils::serialization::{self, Serializable},
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
};

pub const NUM_FLIPSLICE_POSITIONS: usize =
    two_phase::NUM_EDGE_ORIENTATIONS * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1;
pub const NUM_FLIPSLICE_SYMMETRY_CLASSES: usize = 64430;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SymmetryReduction {
    class: u16,
    d4h_symmetry_index: u8,
}

impl SymmetryReduction {
    const UNINITIALIZED: Self = Self {
        class: u16::MAX,
        d4h_symmetry_index: u8::MAX,
    };

    pub fn class(self) -> usize {
        self.class as usize
    }

    pub fn d4h_symmetry_index(self) -> u8 {
        self.d4h_symmetry_index
    }
}

impl Serializable<3> for SymmetryReduction {
    fn serialize(self) -> [u8; 3] {
        let mut bytes = [0; 3];
        bytes[0..2].copy_from_slice(&self.class.serialize());
        bytes[2..3].copy_from_slice(&self.d4h_symmetry_index.serialize());
        bytes
    }

    fn deserialize(bytes: [u8; 3]) -> Self {
        Self {
            class: u16::deserialize(bytes[0..2].try_into().unwrap()),
            d4h_symmetry_index: u8::deserialize(bytes[2..3].try_into().unwrap()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct FlipsliceSymmetryReductionTable {
    reduction: Arc<[SymmetryReduction]>,
    representant: Arc<[u32]>,
}

impl FlipsliceSymmetryReductionTable {
    pub fn new() -> Self {
        let mut reduction = vec![SymmetryReduction::UNINITIALIZED; NUM_FLIPSLICE_POSITIONS];
        let mut representant = vec![0; NUM_FLIPSLICE_SYMMETRY_CLASSES];

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut class = 0;
        let mut edges = Edges::IDENTITY;
        for e_edge_permutation in 0..index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_1 {
            edges.set_e_edge_permutation_index(
                e_edge_permutation * index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2,
            );
            for edge_orientation in 0..two_phase::NUM_EDGE_ORIENTATIONS {
                let idx = e_edge_permutation * two_phase::NUM_EDGE_ORIENTATIONS + edge_orientation;
                if reduction[idx] != SymmetryReduction::UNINITIALIZED {
                    continue;
                }

                edges.orientation = Orientation::from_index(edge_orientation);

                reduction[idx] = SymmetryReduction {
                    class: class as u16,
                    d4h_symmetry_index: 0,
                };
                representant[class] = idx as u32;
                for (d4h_symmetry_index, sym) in d4h_subgroup.iter().enumerate() {
                    let conj_cube = {
                        let sym_cube = Rubiks3x3x3::from_symmetry(*sym).edges;
                        let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                        sym_cube_inv * edges * sym_cube
                    };
                    let new_idx = {
                        let new_e_edge_permutation = conj_cube.get_e_edge_permutation_index()
                            / index_mappings::NUM_E_EDGE_PERMUTATIONS_PHASE_2;
                        let new_edge_orientation = conj_cube.orientation.to_index();
                        new_e_edge_permutation * two_phase::NUM_EDGE_ORIENTATIONS
                            + new_edge_orientation
                    };
                    if reduction[new_idx] == SymmetryReduction::UNINITIALIZED {
                        reduction[new_idx] = SymmetryReduction {
                            class: class as u16,
                            d4h_symmetry_index: d4h_symmetry_index as u8,
                        };
                    }
                }
                class += 1;
            }
        }

        Self {
            reduction: Arc::from(reduction),
            representant: Arc::from(representant),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            reduction: Arc::from(serialization::deserialize_table(
                NUM_FLIPSLICE_POSITIONS,
                reader,
            )?),
            representant: Arc::from(serialization::deserialize_table(
                NUM_FLIPSLICE_SYMMETRY_CLASSES,
                reader,
            )?),
        })
    }

    pub(crate) fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        serialization::serialize_table(&self.reduction, writer)?;
        serialization::serialize_table(&self.representant, writer)?;
        Ok(())
    }

    pub(crate) fn reduce(&self, flipslice_idx: usize) -> SymmetryReduction {
        debug_assert!(flipslice_idx < NUM_FLIPSLICE_POSITIONS);
        self.reduction[flipslice_idx]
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
