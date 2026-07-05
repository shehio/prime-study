use rand::Rng;
use crate::common::{Kind, mod_pow};

pub fn is_composite(n: u64, rounds: u32) -> Kind {
    if n < 2 {
        return Kind::Composite;
    }
    if n < 4 {
        return Kind::ProbablyPrime;
    }
    if n == 4 {
        return Kind::Composite;
    }

    let (d, s) = find_s_d(n);
    let mut rng = rand::thread_rng();

    for _i in 0..rounds {
        let a: u64 = rng.gen_range(2 .. n - 2);
        let mut x = mod_pow(a, d, n);
        let mut y = 0;

        for _j in 0..s {
            y = mod_pow(x, 2, n);
            if y == 1 && x != 1u64 && x != (n - 1) {
                return Kind::Composite;
            }
            x = y;
        }

        if y != 1 {
            return Kind::Composite;
        }
    }

    return Kind::ProbablyPrime;
}

fn find_s_d(n: u64) -> (u64, u64) {
    let mut s = n - 1;
    let mut d = 0;
    loop {
        if s % 2 == 0 {
            s /= 2;
            d += 1;
        } else {
            return (s, d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_numbers() {
        assert_eq!(is_composite(0, 5), Kind::Composite);
        assert_eq!(is_composite(1, 5), Kind::Composite);
        assert_eq!(is_composite(2, 5), Kind::ProbablyPrime);
        assert_eq!(is_composite(3, 5), Kind::ProbablyPrime);
        assert_eq!(is_composite(4, 5), Kind::Composite);
    }

    #[test]
    fn primes_are_probably_prime() {
        // Miller-Rabin never reports a prime as composite, so this is deterministic.
        for p in [5u64, 7, 23, 97, 7919] {
            assert_eq!(is_composite(p, 10), Kind::ProbablyPrime);
        }
    }

    #[test]
    fn composites_are_detected() {
        // At least 3/4 of the bases are witnesses for each composite, so the
        // failure odds over 20 rounds are negligible. 561 is a Carmichael number
        // that fools the Fermat test but not Miller-Rabin.
        for c in [9u64, 15, 221, 561, 1105] {
            assert_eq!(is_composite(c, 20), Kind::Composite);
        }
    }
}
