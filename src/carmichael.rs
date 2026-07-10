use crate::common::{CompositeKind, get_factors};
use crate::common::CompositeKind::Composite;

use mod_exp::mod_exp;

// Classifies a composite number. Primes (and 0, 1) are not Carmichael numbers
// by definition, so they are reported as Composite here for lack of a better label.
pub fn is_carmichael(n: u64) -> CompositeKind {
    if get_factors(n).len() <= 2 {
        return Composite;
    }

    let mut liar = false;
    let mut charmichael = true;

    for i in 2 .. n - 1 {
        // This could also be expressed as mod_exp(i, n_64 - 1, n_64) == 1, only for i that is
        // relatively prime to n_64.
        if mod_exp(i, n, n) == i {
            liar = true;
        } else {
            charmichael = false;
        }

        if liar && !charmichael {
            return CompositeKind::FermatLiar;
        }
    }

    if charmichael {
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
    }

    #[test]
    fn plain_composites_and_primes() {
        assert_eq!(is_carmichael(8), CompositeKind::Composite);
        // Primes are not Carmichael numbers.
        assert_eq!(is_carmichael(7), CompositeKind::Composite);
        assert_eq!(is_carmichael(0), CompositeKind::Composite);
        assert_eq!(is_carmichael(1), CompositeKind::Composite);
    }
}