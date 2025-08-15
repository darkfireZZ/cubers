use {
    crate::{
        groups::{CubeSymmetry, Permutation},
        rubiks3x3x3::{Corners, Rubiks3x3x3, two_phase},
        utils::serialization::{self, Serializable},
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
};

pub const NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES: usize = 2768;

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
pub struct CornerPermutationSymmetryReductionTable {
    reduction: Arc<[SymmetryReduction]>,
    representant: Arc<[u16]>,
}

impl CornerPermutationSymmetryReductionTable {
    pub fn new() -> Self {
        let mut reduction =
            vec![SymmetryReduction::UNINITIALIZED; two_phase::NUM_CORNER_PERMUTATIONS];
        let mut representant = vec![0; NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES];

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut class = 0;
        let mut corners = Corners::IDENTITY;
        for corner_permutation in 0..two_phase::NUM_CORNER_PERMUTATIONS {
            if reduction[corner_permutation] != SymmetryReduction::UNINITIALIZED {
                continue;
            }

            corners.permutation = Permutation::from_index(corner_permutation);

            reduction[corner_permutation] = SymmetryReduction {
                class,
                d4h_symmetry_index: 0,
            };
            representant[class as usize] = corner_permutation as u16;
            for (d4h_symmetry_index, sym) in d4h_subgroup.iter().enumerate() {
                let conj_cube = {
                    let sym_cube = Rubiks3x3x3::from_symmetry(*sym).corners;
                    let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).corners;
                    sym_cube_inv * corners * sym_cube
                };
                let new_corner_permutation = conj_cube.permutation.to_index();
                if reduction[new_corner_permutation] == SymmetryReduction::UNINITIALIZED {
                    reduction[new_corner_permutation] = SymmetryReduction {
                        class,
                        d4h_symmetry_index: d4h_symmetry_index as u8,
                    };
                }
            }
            class += 1;
        }

        Self {
            reduction: Arc::from(reduction),
            representant: Arc::from(representant),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            reduction: Arc::from(serialization::deserialize_table(
                two_phase::NUM_CORNER_PERMUTATIONS,
                reader,
            )?),
            representant: Arc::from(serialization::deserialize_table(
                NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES,
                reader,
            )?),
        })
    }

    pub(crate) fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        serialization::serialize_table(&self.reduction, writer)?;
        serialization::serialize_table(&self.representant, writer)?;
        Ok(())
    }

    pub(crate) fn reduce(&self, corner_permutation: usize) -> SymmetryReduction {
        debug_assert!(corner_permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        self.reduction[corner_permutation]
    }

    pub(crate) fn representant(&self, symmetry_class: usize) -> usize {
        debug_assert!(symmetry_class < NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES);
        self.representant[symmetry_class] as usize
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
