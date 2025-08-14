//! Various utilities.

pub(crate) mod serialization;

/// The maximum `N` such that `N!` (`N` factorial) fits within a [`usize`].
// This needs to be public because it is used in doc tests.
// TODO: This should not be public.
#[doc(hidden)]
pub const FACTORIAL_MAX_N: usize = max_n_for_unique_index();

const fn max_n_for_unique_index() -> usize {
    let mut n = 2;
    let mut fac: usize = 1;
    loop {
        let (new_fac, overflowed) = fac.overflowing_mul(n);
        if overflowed {
            return n - 1;
        }
        fac = new_fac;
        n += 1;
    }
}

/// Calculates the factorial of `n`.
///
/// # Panics
///
/// If `n > FACTORIAL_MAX_N`.
pub(crate) const fn factorial(n: usize) -> usize {
    assert!(n <= FACTORIAL_MAX_N, "n out of range");

    let mut i = 2;
    let mut fac = 1;
    while i <= n {
        fac *= i;
        i += 1;
    }
    fac
}

// FIXME: This works in all places where it is used, but we should maybe handle overflows somehow?
/// Computes the binomial coefficient `n` choose `k`.
///
// FIXME: This may already produce wrong results even if the result fits in a [`usize`].
/// Ignores overflows. Use only when you're sure the result (and the intermediate calculations)
/// fit in a [`usize`].
pub(crate) fn binomial_coefficient(n: usize, k: usize) -> usize {
    if k > n {
        return 0;
    }

    let mut result: usize = 1;
    let k = k.min(n - k);

    for i in 0..k {
        result = result * (n - i) / (i + 1);
    }

    result
}

// TODO: Document
// TODO: This is potentially quite slow and could be optimized
pub(crate) fn update_distance_from_mod_3(old_distance: usize, new_distance_mod_3: usize) -> usize {
    debug_assert!(new_distance_mod_3 < 3);
    debug_assert!((old_distance != 0) || (new_distance_mod_3 != 2));

    let old_distance_mod_3 = old_distance % 3;

    if new_distance_mod_3 == old_distance_mod_3 {
        old_distance
    } else if (new_distance_mod_3 + 1) % 3 == old_distance_mod_3 {
        old_distance - 1
    } else if new_distance_mod_3 == (old_distance + 1) % 3 {
        old_distance + 1
    } else {
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factorial_test() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(1), 1);
        assert_eq!(factorial(2), 2);
        assert_eq!(factorial(3), 6);
        assert_eq!(factorial(7), 5040);
        assert_ne!(factorial(FACTORIAL_MAX_N), 0);
    }

    #[test]
    #[should_panic]
    fn factorial_panicks() {
        factorial(FACTORIAL_MAX_N + 1);
    }

    #[test]
    fn binomial_coefficient_test() {
        assert_eq!(binomial_coefficient(5, 2), 10);
        assert_eq!(binomial_coefficient(10, 0), 1);
        assert_eq!(binomial_coefficient(10, 10), 1);
        assert_eq!(binomial_coefficient(10, 11), 0);
        assert_eq!(binomial_coefficient(0, 0), 1);
        assert_eq!(binomial_coefficient(1, 0), 1);
        assert_eq!(binomial_coefficient(1, 1), 1);
        assert_eq!(binomial_coefficient(5, 2), 10);
        assert_eq!(binomial_coefficient(6, 3), 20);
        assert_eq!(binomial_coefficient(10, 5), 252);
        assert_eq!(binomial_coefficient(12, 6), 924);
        assert_eq!(binomial_coefficient(15, 7), 6435);
        assert_eq!(binomial_coefficient(17, 8), 24310);
    }
}
