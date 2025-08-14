use crate::{
    groups::Permutation,
    rubiks3x3x3::{
        self,
        edges::{self, BL, BR, DB, DF, DL, DR, Edges, FL, FR, UB, UF, UL, UR},
    },
    utils,
};

// TODO: Move all of this to two_phase
// TODO: Move all these constants somewhere else?

pub const NUM_UD_EDGE_PERMUTATIONS: usize = 40320;

pub const NUM_D_EDGE_PERMUTATIONS: usize = 11880;
pub const NUM_U_EDGE_PERMUTATIONS: usize = 11880;
pub const NUM_E_EDGE_PERMUTATIONS: usize = 11880;

pub const NUM_E_EDGE_PERMUTATIONS_PHASE_1: usize = 495;

pub const NUM_E_EDGE_PERMUTATIONS_PHASE_2: usize = FACTORIAL_4;
pub const NUM_U_EDGE_PERMUTATIONS_PHASE_2: usize = 1680;
pub const NUM_D_EDGE_PERMUTATIONS_PHASE_2: usize = 1680;

pub const FACTORIAL_4: usize = utils::factorial(4);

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
            self.get_e_edge_permutation_index() < NUM_E_EDGE_PERMUTATIONS_PHASE_2,
            "E-slice edges not all located in E-slice"
        );

        let u_edge_perm = self.get_u_edge_permutation_index();
        let d_edge_perm = self.get_d_edge_permutation_index();
        (u_edge_perm * FACTORIAL_4) + (d_edge_perm % FACTORIAL_4)
    }

    /// Decode the positions of the U- and D-layer edges from a unique index.
    ///
    /// Index 0 corresponds to the solved state.
    ///
    /// This function will not behave correctly if `idx >= 40320`.
    pub fn set_ud_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_UD_EDGE_PERMUTATIONS);

        let u_edge_perm = idx / FACTORIAL_4;
        let d_edge_perm = idx % FACTORIAL_4;

        let d_edge_perm = *Permutation::<4>::from_index(d_edge_perm).as_array();

        self.set_u_edge_permutation_index(u_edge_perm);
        let mut perm = *self.permutation.as_array();
        let mut i = 0;
        for edge in &mut perm {
            if *edge >= DR && *edge <= DB {
                *edge = DR + d_edge_perm[i];
                i += 1;
                if i >= 4 {
                    break;
                }
            }
        }

        self.permutation = Permutation::from_array_unchecked(perm);
    }

    /// Encode the positions of the E-slice edges FR, FL, BL, BR in a unique index.
    ///
    /// The index is guaranteed to be in `[0, 24)` if the E-slice edges are located in the E-slice
    /// and it is guaranteed to be 0 for the solved state.
    pub fn get_e_edge_permutation_index(&self) -> usize {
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
        let b = Permutation::from_array_unchecked(edge4.map(|i| i - edges::FR)).to_index();

        FACTORIAL_4 * a + b
    }

    /// Decode the positions of the E-slice edges FR, FL, BL, BR from a unique index.
    ///
    /// Indices in `[0, 24)` correspond to states where the E-slice edges are located in the
    /// E-slice and index 0 corresponds to the solved state.
    ///
    /// This function will not behave correctly if `idx >= 11880`.
    pub fn set_e_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_E_EDGE_PERMUTATIONS);

        let other_edges = [UR, UF, UL, UB, DR, DF, DL, DB];
        let b = idx % FACTORIAL_4; // Permutation
        let mut a = idx / FACTORIAL_4; // Location
        let mut permutation = [usize::MAX; rubiks3x3x3::NUM_EDGES]; // Invalidate all edge positions

        let e_slice_edges: [usize; 4] =
            Permutation::from_index(b).as_array().map(|i| i + edges::FR);

        // Set the E-slice edges
        let mut x = 4;
        for j in UR..=BR {
            let bin_coeff = utils::binomial_coefficient(11 - j, x);
            if a >= bin_coeff {
                permutation[j] = e_slice_edges[4 - x];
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

        self.permutation = Permutation::from_array_unchecked(permutation);
    }

    /// Encode the positions of the U-layer edges UR, UF, UL, UB in a unique index.
    ///
    /// The index is guaranteed to be in `[0, 1680)` if none of the U-layer edges are located in the
    /// E-slice.
    /// The solved state has index 0.
    pub fn get_u_edge_permutation_index(&self) -> usize {
        let mut a = 0;
        let mut x = 0;
        let mut edge4 = [0; 4];
        let mut permutation = *self.permutation.as_array();

        permutation.rotate_left(4);
        permutation[0..8].rotate_left(4);

        // Compute the index `a` for the positions of the U edges
        for j in (UR..=BR).rev() {
            if (UR..=UB).contains(&permutation[j]) {
                a += utils::binomial_coefficient(11 - j, x + 1);
                edge4[3 - x] = permutation[j];
                x += 1;
            }
        }

        // Compute the permutation index `b` for the 4 U edges
        let b = Permutation::from_array_unchecked(edge4).to_index();

        FACTORIAL_4 * a + b
    }

    /// Decode the positions of the U-layer edges UR, UF, UL, UB from a unique index.
    ///
    /// The solved state corresponds to index 0.
    /// Indices `< 1680` correspond to positions where no U-layer edges are located in the
    /// E-slice.
    /// This function will not behave correctly if `idx >= 11880`.
    pub fn set_u_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_U_EDGE_PERMUTATIONS);

        let other_edges = [DR, DF, DL, DB, FR, FL, BL, BR];
        let b = idx % FACTORIAL_4; // Permutation
        let mut a = idx / FACTORIAL_4; // Location
        let mut permutation = [usize::MAX; rubiks3x3x3::NUM_EDGES]; // Invalidate all edge positions

        let u_layer_edges: [usize; 4] = *Permutation::from_index(b).as_array();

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

        permutation[0..8].rotate_right(4);
        permutation.rotate_right(4);

        // Set the remaining edges
        let mut x = 0;
        for j in UR..=BR {
            if permutation[j] == usize::MAX {
                permutation[j] = other_edges[x];
                x += 1;
            }
        }

        self.permutation = Permutation::from_array_unchecked(permutation);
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
        let b = Permutation::from_array_unchecked(edge4.map(|i| i - edges::DR)).to_index();

        FACTORIAL_4 * a + b
    }

    /// Decode the positions of the D-layer edges DR, DF, DL, DB from a unique index.
    ///
    /// The solved state corresponds to index 0.
    /// Indices `< 1680` correspond to positions where no D-layer edges are located in the
    /// E-slice.
    /// This function will not behave correctly if `idx >= 11880`.
    pub fn set_d_edge_permutation_index(&mut self, idx: usize) {
        debug_assert!(idx < NUM_D_EDGE_PERMUTATIONS);

        let other_edges = [FR, FL, BL, BR, UR, UF, UL, UB];
        let b = idx % FACTORIAL_4; // Permutation
        let mut a = idx / FACTORIAL_4; // Location
        let mut permutation = [usize::MAX; rubiks3x3x3::NUM_EDGES]; // Invalidate all edge positions

        let d_layer_edges: [usize; 4] =
            Permutation::from_index(b).as_array().map(|i| i + edges::DR);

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

        self.permutation = Permutation::from_array_unchecked(permutation);
    }
}

/// Combine a U-edge permutation index with a D-edge permutation index.
///
/// This should only be used if both indices are compatible in the sense that they describe the
/// same cube.
/// If they don't, this function will not work correctly.
pub fn combine_u_and_d_edge_permutation_indices(u_edge_perm: usize, d_edge_perm: usize) -> usize {
    debug_assert!(u_edge_perm < NUM_U_EDGE_PERMUTATIONS_PHASE_2);
    debug_assert!(d_edge_perm < NUM_D_EDGE_PERMUTATIONS_PHASE_2);

    let ud_edge_perm = (u_edge_perm * FACTORIAL_4) + (d_edge_perm % FACTORIAL_4);

    #[cfg(debug_assertions)]
    {
        let mut edges = Edges::IDENTITY;
        edges.set_ud_edge_permutation_index(ud_edge_perm);
        debug_assert_eq!(edges.get_u_edge_permutation_index(), u_edge_perm);
        debug_assert_eq!(edges.get_d_edge_permutation_index(), d_edge_perm);
    }

    ud_edge_perm
}

#[cfg(test)]
mod tests {
    use {super::*, crate::rubiks3x3x3::edges};

    mod e_edge_permutation_index {
        use {super::*, crate::rubiks3x3x3::edges::E_EDGES};

        #[test]
        fn bijective() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_E_EDGE_PERMUTATIONS {
                edges.set_e_edge_permutation_index(idx);
                let bijected = edges.get_e_edge_permutation_index();
                assert_eq!(idx, bijected);
            }
        }

        #[test]
        fn e_slice_edges_in_e_slice_phase_2() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_E_EDGE_PERMUTATIONS_PHASE_2 {
                edges.set_e_edge_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for edge in E_EDGES {
                    assert!(perm[FR..=BR].iter().find(|elem| **elem == edge).is_some());
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_e_edge_permutation_index(), 0);
            let mut edges = Edges::F2;
            edges.set_e_edge_permutation_index(0);
            assert_eq!(edges, Edges::IDENTITY);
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
        fn u_edge_edges_not_in_e_slice_phase_2() {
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
        fn e_slice_edges_in_e_slice_phase_2() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_U_EDGE_PERMUTATIONS_PHASE_2 {
                edges.set_u_edge_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for pos in E_EDGES {
                    assert!(perm[pos] >= edges::FR);
                    assert!(perm[pos] <= edges::BR);
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_u_edge_permutation_index(), 0);
            let mut edges = Edges::F2;
            edges.set_u_edge_permutation_index(0);
            assert_eq!(edges, Edges::IDENTITY);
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
        fn d_edge_edges_not_in_e_slice_phase_2() {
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
        fn e_slice_edges_in_e_slice_phase_2() {
            let mut edges = Edges::IDENTITY;
            for idx in 0..NUM_D_EDGE_PERMUTATIONS_PHASE_2 {
                edges.set_d_edge_permutation_index(idx);
                let perm = edges.permutation.as_array();
                for pos in E_EDGES {
                    assert!(perm[pos] >= edges::FR);
                    assert!(perm[pos] <= edges::BR);
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_d_edge_permutation_index(), 0);
            let mut edges = Edges::F2;
            edges.set_d_edge_permutation_index(0);
            assert_eq!(edges, Edges::IDENTITY);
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
                for edge in edges::E_EDGES {
                    assert!(perm[FR..=BR].iter().find(|elem| **elem == edge).is_some());
                }
            }
        }

        #[test]
        fn index_0_is_solved() {
            assert_eq!(Edges::IDENTITY.get_ud_edge_permutation_index(), 0);
        }
    }

    #[test]
    fn combine_u_and_d_edge_permutation_indices_consistent() {
        let mut edges = Edges::IDENTITY;
        for ud_edge_perm in 0..NUM_UD_EDGE_PERMUTATIONS {
            edges.set_ud_edge_permutation_index(ud_edge_perm);
            let u_edge_perm = edges.get_u_edge_permutation_index();
            let d_edge_perm = edges.get_d_edge_permutation_index();
            let combined_ud_edge_perm =
                combine_u_and_d_edge_permutation_indices(u_edge_perm, d_edge_perm);
            assert_eq!(ud_edge_perm, combined_ud_edge_perm);
        }
    }
}
