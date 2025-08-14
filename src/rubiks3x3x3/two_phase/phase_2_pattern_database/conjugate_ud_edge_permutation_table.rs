use {
    crate::{
        groups::CubeSymmetry,
        rubiks3x3x3::{Edges, Rubiks3x3x3, index_mappings},
        utils::serialization,
    },
    std::{
        io::{self, Read, Write},
        sync::Arc,
    },
};

#[derive(Clone, Debug)]
pub struct ConjugateUdEdgePermutationTable {
    table: Arc<[u16]>,
}

impl ConjugateUdEdgePermutationTable {
    const LEN: usize = index_mappings::NUM_UD_EDGE_PERMUTATIONS * CubeSymmetry::ORDER_D4H_SUBGROUP;

    pub fn new() -> Self {
        let d4h_subgroup = CubeSymmetry::d4h_subgroup();
        let mut edges = Edges::IDENTITY;
        let mut table = vec![0; Self::LEN];
        for ud_edge_perm_idx in 0..index_mappings::NUM_UD_EDGE_PERMUTATIONS {
            edges.set_ud_edge_permutation_index(ud_edge_perm_idx);
            for sym_idx in 0..CubeSymmetry::ORDER_D4H_SUBGROUP {
                let sym = d4h_subgroup[sym_idx];
                let sym_cube = Rubiks3x3x3::from_symmetry(sym).edges;
                let sym_cube_inv = Rubiks3x3x3::from_symmetry(sym.inverse()).edges;
                let conj_cube = sym_cube * edges * sym_cube_inv;
                table[ud_edge_perm_idx * CubeSymmetry::ORDER_D4H_SUBGROUP + sym_idx] =
                    conj_cube.get_ud_edge_permutation_index() as u16;
            }
        }
        Self {
            table: Arc::from(table),
        }
    }

    pub fn conjugate(&self, permutation: usize, d4h_symmetry_index: u8) -> usize {
        debug_assert!(permutation < index_mappings::NUM_UD_EDGE_PERMUTATIONS);
        debug_assert!((d4h_symmetry_index as usize) < CubeSymmetry::ORDER_D4H_SUBGROUP);
        self.table[permutation * CubeSymmetry::ORDER_D4H_SUBGROUP + (d4h_symmetry_index as usize)]
            as usize
    }

    pub fn deserialize<R: Read>(reader: &mut R) -> io::Result<Self> {
        Ok(Self {
            table: Arc::from(serialization::deserialize_table(Self::LEN, reader)?),
        })
    }

    pub fn serialize<W: Write>(&self, writer: &mut W) -> io::Result<()> {
        serialization::serialize_table(&self.table, writer)
    }
}
