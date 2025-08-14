use {
    crate::{
        groups::{CubeSymmetry, Permutation},
        rubiks3x3x3::{Corners, Rubiks3x3x3, two_phase},
        utils::serialization,
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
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
        let mut class = vec![INVALID; two_phase::NUM_CORNER_PERMUTATIONS];
        let mut symmetry = vec![0; two_phase::NUM_CORNER_PERMUTATIONS];
        let mut representant = vec![0; NUM_CORNER_PERMUTATION_SYMMETRY_CLASSES];

        let d4h_subgroup = CubeSymmetry::d4h_subgroup();

        let mut class_idx = 0;
        let mut corners = Corners::IDENTITY;
        for corner_permutation in 0..two_phase::NUM_CORNER_PERMUTATIONS {
            if class[corner_permutation] != INVALID {
                continue;
            }

            corners.permutation = Permutation::from_index(corner_permutation);

            class[corner_permutation] = class_idx as u16;
            symmetry[corner_permutation] = 0;
            representant[class_idx] = corner_permutation as u16;
            for (sym_idx, sym) in d4h_subgroup.iter().enumerate() {
                let sym_cube = Rubiks3x3x3::from_symmetry(*sym).corners;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).corners;
                let conj_cube = sym_cube_inv * corners * sym_cube;
                let new_corner_permutation = conj_cube.permutation.to_index();
                if class[new_corner_permutation] == INVALID {
                    class[new_corner_permutation] = class_idx as u16;
                    symmetry[new_corner_permutation] = sym_idx as u8;
                }
            }
            class_idx += 1;
        }

        Self {
            class: Arc::from(class),
            symmetry: Arc::from(symmetry),
            representant: Arc::from(representant),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            class: Arc::from(serialization::deserialize_table(
                two_phase::NUM_CORNER_PERMUTATIONS,
                reader,
            )?),
            symmetry: Arc::from(serialization::deserialize_table(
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
        serialization::serialize_table(&self.class, writer)?;
        serialization::serialize_table(&self.symmetry, writer)?;
        serialization::serialize_table(&self.representant, writer)?;
        Ok(())
    }

    pub(crate) fn symmetry_class(&self, corner_permutation: usize) -> usize {
        debug_assert!(corner_permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        self.class[corner_permutation] as usize
    }

    pub(crate) fn d4h_symmetry_index(&self, corner_permutation: usize) -> u8 {
        debug_assert!(corner_permutation < two_phase::NUM_CORNER_PERMUTATIONS);
        self.symmetry[corner_permutation]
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
