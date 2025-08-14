use {
    crate::{
        groups::{CubeSymmetry, Orientation},
        rubiks3x3x3::{Rubiks3x3x3, two_phase},
        utils::serialization,
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
};

#[derive(Clone, Debug)]
pub struct ConjugateCornerOrientationTable {
    table: Arc<[u16]>,
}

impl ConjugateCornerOrientationTable {
    const LEN: usize = two_phase::NUM_CORNER_ORIENTATIONS * CubeSymmetry::ORDER_D4H_SUBGROUP;

    pub fn new() -> Self {
        let d4h_subgroup = CubeSymmetry::d4h_subgroup();
        let mut cube = Rubiks3x3x3::IDENTITY;
        let mut table = vec![0; Self::LEN];
        for co_idx in 0..two_phase::NUM_CORNER_ORIENTATIONS {
            cube.corners.orientation = Orientation::from_index(co_idx);
            for sym_idx in 0..CubeSymmetry::ORDER_D4H_SUBGROUP {
                let sym = d4h_subgroup[sym_idx];
                let sym_cube = Rubiks3x3x3::from_symmetry(sym);
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse());
                let conj_cube = sym_cube * cube * sym_cube_inv;
                table[co_idx * CubeSymmetry::ORDER_D4H_SUBGROUP + sym_idx] =
                    conj_cube.corners.orientation.to_index() as u16;
            }
        }
        Self {
            table: Arc::from(table),
        }
    }

    pub(crate) fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            table: Arc::from(serialization::deserialize_table(Self::LEN, reader)?),
        })
    }

    pub(crate) fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        serialization::serialize_table(&self.table, writer)
    }

    pub fn conjugate(&self, corner_orientation: usize, d4h_symmetry_index: u8) -> usize {
        debug_assert!(corner_orientation < two_phase::NUM_CORNER_ORIENTATIONS);
        debug_assert!((d4h_symmetry_index as usize) < CubeSymmetry::ORDER_D4H_SUBGROUP);
        self.table
            [corner_orientation * CubeSymmetry::ORDER_D4H_SUBGROUP + (d4h_symmetry_index as usize)]
            as usize
    }
}
