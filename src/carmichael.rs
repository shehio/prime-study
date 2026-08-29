use crate::common::{CompositeKind, get_factors, mod_pow, relatively_prime};
use crate::common::CompositeKind::Composite;

// Classifies a composite number. Primes (and 0, 1) are not Carmichael numbers
// by definition, so they are reported as Composite here for lack of a better label.
pub fn is_carmichael(n: u64) -> CompositeKind {
    if get_factors(n).len() <= 2 {
        return Composite;
    }

    let mut liar = false;
    let mut charmichael = true;
    let mut tested = false;

    for i in 2 .. n - 1 {
        // Both Fermat liars and the Carmichael property are only defined for bases
        // coprime to n. A non-coprime base can satisfy the test below without being
        // a liar: 3^6 == 3 mod 6, yet gcd(3, 6) == 3.
        if !relatively_prime(i, n) {
            continue;
        }

        tested = true;
        // For i coprime to n this is the same as mod_pow(i, n - 1, n) == 1, the usual
        // statement of Fermat's little theorem.
        if mod_pow(i, n, n) == i {
            liar = true;
        } else {
            charmichael = false;
        }

        if liar && !charmichael {
            return CompositeKind::FermatLiar;
        }
    }

    // Without a single coprime base in range, "every coprime base is a liar" holds
    // vacuously; n = 4 and n = 6 reach here that way and are not Carmichael.
    if charmichael && tested {
        return CompositeKind::Carmichael;
    }

    return Composite;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carmichael_numbers() {
        assert_eq!(is_carmichael(561), CompositeKind::Carmichael);
        assert_eq!(is_carmichael(1105), CompositeKind::Carmichael);
    }

    #[test]
    fn fermat_liars() {
        // 4 is a Fermat liar for 15, but 2 is a witness.
        assert_eq!(is_carmichael(15), CompositeKind::FermatLiar);
        // 8^20 == 1 mod 21, and gcd(8, 21) == 1.
        assert_eq!(is_carmichael(21), CompositeKind::FermatLiar);
    }

    #[test]
    fn plain_composites_and_primes() {
        assert_eq!(is_carmichael(8), CompositeKind::Composite);
        // No base coprime to these is a Fermat liar. Only non-coprime bases satisfy
        // a^n == a mod n for them, and those are not liars.
        for n in [6u64, 10, 12, 14, 18, 20, 22] {
            assert_eq!(is_carmichael(n), CompositeKind::Composite);
        }
        // 4 and 6 have no coprime base in 2..n-1 at all, so "every coprime base is
        // a liar" holds vacuously; that must not read as Carmichael.
        assert_eq!(is_carmichael(4), CompositeKind::Composite);
        // Primes are not Carmichael numbers.
        assert_eq!(is_carmichael(7), CompositeKind::Composite);
        assert_eq!(is_carmichael(0), CompositeKind::Composite);
        assert_eq!(is_carmichael(1), CompositeKind::Composite);
    }
}