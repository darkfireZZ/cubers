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
/// # Examples
///
/// ```
/// use cubers::utils;
/// assert_eq!(utils::factorial(0), 1);
/// assert_eq!(utils::factorial(1), 1);
/// assert_eq!(utils::factorial(2), 2);
/// assert_eq!(utils::factorial(3), 6);
/// assert_eq!(utils::factorial(7), 5040);
/// assert_ne!(utils::factorial(utils::FACTORIAL_MAX_N), 0)
/// ```
///
/// # Panics
///
/// If `n > FACTORIAL_MAX_N`.
/// ```should_panic
/// use cubers::utils;
/// utils::factorial(utils::FACTORIAL_MAX_N + 1);
/// ```
pub const fn factorial(n: usize) -> usize {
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
