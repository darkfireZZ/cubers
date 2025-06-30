//! Various utilities.

/// The maximum `N` such that `N!` (`N` factorial) fits within a [`usize`].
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
    if n > FACTORIAL_MAX_N {
        panic!("n out of range");
    }
    let mut i = 2;
    let mut fac = 1;
    while i <= n {
        fac *= i;
        i += 1;
    }
    fac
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
}

