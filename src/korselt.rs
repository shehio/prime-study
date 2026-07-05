use crate::common::{CompositeKind, divides, get_factors, is_square};
use crate::common::CompositeKind::Composite;

// Korselt's criterion: n is a Carmichael number iff it is composite, square-free,
// and p - 1 divides n - 1 for every prime factor p of n.
pub fn is_carmichael(n: u64) -> CompositeKind {
    let factors = get_factors(n);

    // Carmichael numbers are composite by definition; primes (and 0, 1) have
    // at most two factors.
    if factors.len() <= 2 {
        return Composite;
    }

    for i in factors {

        // 1 is a square free number and i - 1 is zero, so it can't divide n - 1.
        if i == 1 {
            continue;
        }

        // Testing if n is square free. Note that factors contain n.
        if is_square(i) {
            return Composite
        }

        // Korselt's divisibility condition for the prime factors of n. A number
        // is prime exactly when its only factors are 1 and itself.
        if get_factors(i).len() == 2 && !divides(i - 1, n - 1) {
            return Composite
        }
    }

    return CompositeKind::Carmichael;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carmichael_numbers() {
        assert_eq!(is_carmichael(561), CompositeKind::Carmichael);
        assert_eq!(is_carmichael(1105), CompositeKind::Carmichael);
        assert_eq!(is_carmichael(1729), CompositeKind::Carmichael);
    }

    #[test]
    fn non_carmichael_numbers() {
        // Not square-free.
        assert_eq!(is_carmichael(120), CompositeKind::Composite);
        assert_eq!(is_carmichael(12), CompositeKind::Composite);
        // Square-free, but 3 - 1 does not divide 15 - 1.
        assert_eq!(is_carmichael(15), CompositeKind::Composite);
        // Primes are not Carmichael numbers.
        assert_eq!(is_carmichael(7), CompositeKind::Composite);
        assert_eq!(is_carmichael(1), CompositeKind::Composite);
    }
}