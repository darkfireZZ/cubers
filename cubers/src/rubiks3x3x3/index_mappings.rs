use crate::{
    groups::Permutation,
    rubiks3x3x3::edges::{BL, BR, DB, DF, DL, DR, E_EDGES, Edges, FL, FR, UB, UF, UL, UR},
    utils,
};

pub const NUM_UD_EDGE_PERMUTATIONS: usize = 40320;

pub const NUM_D_EDGE_PERMUTATIONS: usize = 11880;
pub const NUM_U_EDGE_PERMUTATIONS: usize = 11880;
pub const NUM_E_EDGE_PERMUTATIONS: usize = 11880;

pub const NUM_E_EDGE_PERMUTATIONS_PHASE_1: usize = 495;

pub const NUM_E_EDGE_PERMUTATIONS_PHASE_2: usize = 24;
pub const NUM_U_EDGE_PERMUTATIONS_PHASE_2: usize = 1680;
pub const NUM_D_EDGE_PERMUTATIONS_PHASE_2: usize = 1680;

impl Edges {
    /// Encode the positions of the U- and D-layer edges in a unique index.
    ///
    /// This function may only be used if all the E-slice edges are located somewhere in the
    /// E-slice.
    /// Otherwise the behaviour of this function is undefined.
    ///
    /// Index 0 corresponds to the solved cube.
    pub fn get_ud_edge_permutation_index(&self) -> usize {
        debug_assert!(
            self.get_e_slice_permutation_index() < 24,
            "E-slice edges not all located in E-slice"
        );
        let perm = self.permutation.as_array()[0..8]
            .try_into()
            .expect("is always of length 8");
        unsafe { Permutation::<8>::from_array_unchecked(perm) }.to_index()
    }

    /// Decode the positions of the U- and D-layer edges from a unique index.
    ///
    /// Index 0 corresponds to the solved state.
    ///
    /// This function will not behave correctly if `idx >= 40320`.
    pub fn set_ud_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_UD_EDGE_PERMUTATIONS);

        let ud_edge_perm = Permutation::<8>::from_index(idx);
        let mut perm = [usize::MAX; 12];
        perm[0..8].copy_from_slice(ud_edge_perm.as_array());
        // We also need to set the E-slice edges to leave the permutation in a valid state.
        perm[8..12].copy_from_slice(&E_EDGES);
        self.permutation = unsafe { Permutation::from_array_unchecked(perm) };
    }

    /// Encode the positions of the E-slice edges FR, FL, BL, BR in a unique index.
    ///
    /// The index is guaranteed to be in `[0, 24)` if the E-slice edges are located in the E-slice
    /// and it is guaranteed to be 0 for the solved state.
    pub fn get_e_slice_permutation_index(&self) -> usize {
        let mut a = 0;
        let mut x = 0;
        let mut edge4 = [0; 4];
        let permutation = self.permutation.as_array();
        // Map the set of locations of the E-slice edges to a unique index.
        for j in (UR..=BR).rev() {
            if (FR <= permutation[j]) && (permutation[j] <= BR) {
                a += utils::binomial_coefficient(11 - j, x + 1);
                edge4[3 - x] = permutation[j];
                x += 1;
            }
        }
        // Map the permutation of the E-slice in edge4 to a unique index.
        let mut b = 0;
        for j in (1..=3).rev() {
            let mut k = 0;
            while edge4[j] != j + 8 {
                edge4[0..=j].rotate_left(1);
                k += 1;
            }
            b = (j + 1) * b + k;
        }

        24 * a + b
    }

    /// Decode the positions of the E-slice edges FR, FL, BL, BR from a unique index.
    ///
    /// Indices in `[0, 24)` correspond to states where the E-slice edges are located in the
    /// E-slice and index 0 corresponds to the solved state.
    ///
    /// This function will not behave correctly if `idx >= 11880`.
    pub fn set_e_slice_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_E_EDGE_PERMUTATIONS);

        let mut slice_edges = [FR, FL, BL, BR];
        let other_edges = [UR, UF, UL, UB, DR, DF, DL, DB];
        let mut b = idx % 24; // Permutation
        let mut a = idx / 24; // Location
        let mut permutation = [usize::MAX; 12]; // Invalidate all edge positions

        // Generate permutation from index b
        let mut j = 1;
        while j < 4 {
            let k = b % (j + 1);
            b /= j + 1;
            slice_edges[0..=j].rotate_right(k);
            j += 1;
        }

        // Set the slice edges
        let mut x = 4;
        for j in UR..=BR {
            let bin_coeff = utils::binomial_coefficient(11 - j, x);
            if a >= bin_coeff {
                permutation[j] = slice_edges[4 - x];
                a -= bin_coeff;
                x -= 1;
            }
        }

        // Set the remaining edges UR..DB
        let mut x = 0;
        for j in UR..=BR {
            if permutation[j] == usize::MAX {
                permutation[j] = other_edges[x];
                x += 1;
            }
        }

        self.permutation = unsafe { Permutation::from_array_unchecked(permutation) };
    }

    /// Encode the positions of the U-layer edges UR, UF, UL, UB in a unique index.
    ///
    /// The index is guaranteed to be in `[0, 1680)` if none of the U-layer edges are located in the
    /// E-slice.
    /// The solved state has index 1656.
    pub fn get_u_edge_permutation_index(&self) -> usize {
        let mut a = 0;
        let mut x = 0;
        let mut edge4 = [0; 4];
        let mut permutation = *self.permutation.as_array();

        permutation.rotate_right(4);

        // Compute the index `a` for the positions of the U edges
        for j in (UR..=BR).rev() {
            if (UR..=UB).contains(&permutation[j]) {
                a += utils::binomial_coefficient(11 - j, x + 1);
                edge4[3 - x] = permutation[j];
                x += 1;
            }
        }

        // Compute the permutation index `b` for the 4 U edges
        let mut b = 0;
        for j in (1..=3).rev() {
            let mut k = 0;
            while edge4[j] != j {
                edge4[0..=j].rotate_left(1);
                k += 1;
            }
            b = (j + 1) * b + k;
        }

        24 * a + b
    }

    // FIXME: It would be prettier if the solved state were index 0
    /// Decode the positions of the U-layer edges UR, UF, UL, UB from a unique index.
    ///
    /// The solved state corresponds to index 1656.
    /// Indices `< 1680` correspond to positions where no U-layer edges are located in the
    /// E-slice.
    /// This function will not behave correctly if `idx >= 11880`.
    pub fn set_u_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_U_EDGE_PERMUTATIONS);

        let mut u_layer_edges = [UR, UF, UL, UB];
        let other_edges = [DR, DF, DL, DB, FR, FL, BL, BR];
        let mut b = idx % 24; // Permutation
        let mut a = idx / 24; // Location
        let mut permutation = [usize::MAX; 12]; // Invalidate all edge positions

        // Generate permutation from index b
        let mut j = 1;
        while j < 4 {
            let mut k = b % (j + 1);
            b /= j + 1;
            while k > 0 {
                u_layer_edges[0..=j].rotate_right(1);
                k -= 1;
            }
            j += 1;
        }

        // Set the U-layer edges
        let mut x = 4;
        for j in UR..=BR {
            let bin_coeff = utils::binomial_coefficient(11 - j, x);
            if a >= bin_coeff {
                permutation[j] = u_layer_edges[4 - x];
                a -= bin_coeff;
                x -= 1;
            }
        }

        // Set the remaining edges
        let mut x = 0;
        for j in UR..=BR {
            if permutation[j] == usize::MAX {
                permutation[j] = other_edges[x];
                x += 1;
            }
        }

        permutation.rotate_left(4);

        self.permutation = unsafe { Permutation::from_array_unchecked(permutation) };
    }

    /// Encode the positions of the D-layer edges DR, DF, DL, DB in a unique index.
    ///
    /// The index is guaranteed to be in `[0, 1680)` if none of the D-layer edges are located in the
    /// E-slice.
    /// The solved state has index 0.
    pub fn get_d_edge_permutation_index(&self) -> usize {
        let mut a = 0;
        let mut x = 0;
        let mut edge4 = [0; 4];
        let mut permutation = *self.permutation.as_array();

        permutation.rotate_right(4);

        // Compute the index `a` for the positions of the D edges
        for j in (UR..=BR).rev() {
            if (DR..=DB).contains(&permutation[j]) {
                a += utils::binomial_coefficient(11 - j, x + 1);
                edge4[3 - x] = permutation[j];
                x += 1;
            }
        }

        // Compute the permutation index `b` for the 4 D edges
        let mut b = 0;
        for j in (1..=3).rev() {
            let mut k = 0;
            while edge4[j] != j + 4 {
                edge4[0..=j].rotate_left(1);
                k += 1;
            }
            b = (j + 1) * b + k;
        }

        24 * a + b
    }

    /// Decode the positions of the D-layer edges DR, DF, DL, DB from a unique index.
    ///
    /// The solved state corresponds to index 0.
    /// This function will not behave correctly if `idx >= 11880`.
    pub fn set_d_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_D_EDGE_PERMUTATIONS);

        let mut d_layer_edges = [DR, DF, DL, DB];
        let other_edges = [FR, FL, BL, BR, UR, UF, UL, UB];
        let mut b = idx % 24; // Permutation
        let mut a = idx / 24; // Location
        let mut permutation = [usize::MAX; 12]; // Invalidate all edge positions

        // Generate permutation from index b
        let mut j = 1;
        while j < 4 {
            let mut k = b % (j + 1);
            b /= j + 1;
            while k > 0 {
                d_layer_edges[0..=j].rotate_right(1);
                k -= 1;
            }
            j += 1;
        }

        // Set the D-layer edges
        let mut x = 4;
        for j in UR..=BR {
            let bin_coeff = utils::binomial_coefficient(11 - j, x);
            if a >= bin_coeff {
                permutation[j] = d_layer_edges[4 - x];
                a -= bin_coeff;
                x -= 1;
            }
        }

        // Set the remaining edges
        let mut x = 0;
        for j in UR..=BR {
            if permutation[j] == usize::MAX {
                permutation[j] = other_edges[x];
                x += 1;
            }
        }

        permutation.rotate_left(4);

        self.permutation = unsafe { Permutation::from_array_unchecked(permutation) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod e_slice_permutation_index {
        use {super::*, crate::rubiks3x3x3::edges::E_EDGES};

        #[test]
        fn bijective() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_E_EDGE_PERMUTATIONS {
                edges.set_e_slice_permutation_index(idx);
                let bijected = edges.get_e_slice_permutation_index();
                assert_eq!(idx, bijected);
            }
        }

        #[test]
        fn e_slice_edges_in_e_slice() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_E_EDGE_PERMUTATIONS_PHASE_2 {
                edges.set_e_slice_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for edge in E_EDGES {
                    assert!(perm[FR..=BR].iter().find(|elem| **elem == edge).is_some());
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_e_slice_permutation_index(), 0);
        }
    }

    mod u_edge_permutation_index {
        use {
            super::*,
            crate::rubiks3x3x3::edges::{E_EDGES, U_EDGES},
        };

        #[test]
        fn bijective() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_U_EDGE_PERMUTATIONS {
                edges.set_u_edge_permutation_index(idx);
                let bijected = edges.get_u_edge_permutation_index();
                assert_eq!(idx, bijected);
            }
        }

        #[test]
        fn u_edge_edges_not_in_e_slice() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_U_EDGE_PERMUTATIONS_PHASE_2 {
                edges.set_u_edge_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for pos in E_EDGES {
                    for edge in U_EDGES {
                        assert_ne!(perm[pos], edge);
                    }
                }
            }
        }

        #[test]
        fn index_1656_is_solved() {
            assert_eq!(Edges::IDENTITY.get_u_edge_permutation_index(), 1656);
        }
    }

    mod d_edge_permutation_index {
        use {
            super::*,
            crate::rubiks3x3x3::edges::{D_EDGES, E_EDGES},
        };

        #[test]
        fn bijective() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_D_EDGE_PERMUTATIONS {
                edges.set_d_edge_permutation_index(idx);
                let bijected = edges.get_d_edge_permutation_index();
                assert_eq!(idx, bijected);
            }
        }

        #[test]
        fn d_edge_edges_not_in_e_slice() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_D_EDGE_PERMUTATIONS_PHASE_2 {
                edges.set_d_edge_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for pos in E_EDGES {
                    for edge in D_EDGES {
                        assert_ne!(perm[pos], edge);
                    }
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_d_edge_permutation_index(), 0);
        }
    }

    mod ud_edge_permutation_index {
        use super::*;

        #[test]
        fn bijective() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_UD_EDGE_PERMUTATIONS {
                edges.set_ud_edge_permutation_index(idx);
                let bijected = edges.get_ud_edge_permutation_index();
                assert_eq!(idx, bijected);
            }
        }

        #[test]
        fn e_slice_edges_in_e_slice() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_UD_EDGE_PERMUTATIONS {
                edges.set_ud_edge_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for edge in E_EDGES {
                    assert!(perm[FR..=BR].iter().find(|elem| **elem == edge).is_some());
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_ud_edge_permutation_index(), 0);
        }
    }
}
