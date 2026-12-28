use rand::Rng;
use crate::common::{Kind, mod_pow};

pub fn is_prime(n: u64, rounds: u32) -> Kind {
    let mut rng = rand::thread_rng();

    if n < 2 || n == 4 {
        return Kind::Composite;
    }
    if n <= 3 {
        return  Kind::Prime
    }

    for _i in 0..rounds {
        let a = rng.gen_range(2 .. n - 2);
        if mod_pow(a, n - 1, n) != 1 {
            return Kind::Composite;
        }
    }

    return Kind::ProbablyPrime;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_numbers() {
        assert_eq!(is_prime(0, 5), Kind::Composite);
        assert_eq!(is_prime(1, 5), Kind::Composite);
        assert_eq!(is_prime(2, 5), Kind::Prime);
        assert_eq!(is_prime(3, 5), Kind::Prime);
        assert_eq!(is_prime(4, 5), Kind::Composite);
    }

    #[test]
    fn primes_are_probably_prime() {
        // Every base passes Fermat's test for a prime, so this is deterministic.
        for p in [5u64, 7, 13, 97, 7919] {
            assert_eq!(is_prime(p, 10), Kind::ProbablyPrime);
        }
    }

    #[test]
    fn composites_are_detected() {
        // Probabilistic, but the failure odds over 25 rounds are negligible.
        for c in [15u64, 21, 91, 221] {
            assert_eq!(is_prime(c, 25), Kind::Composite);
        }
    }
}