use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Kind {
    Composite,
    Prime,
    ProbablyPrime,
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Kind::Composite => write!(f, "Composite"),
            Kind::Prime => write!(f, "Prime"),
            Kind::ProbablyPrime => write!(f, "ProbablyPrime")
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum CompositeKind {
    Composite,
    FermatLiar,
    Carmichael,
}

impl fmt::Display for CompositeKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            CompositeKind::Composite => write!(f, "Composite"),
            CompositeKind::FermatLiar => write!(f, "FermatLiar"),
            CompositeKind::Carmichael => write!(f, "Carmichael")
        }
    }
}

pub fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 { return 0 }
    let mut result: u64 = 1;
    base = base % modulus;
    while exp > 0 {
        if exp % 2 == 1 {
            result = (result as u128 * base as u128 % modulus as u128) as u64;
        }
        exp = exp >> 1;
        base = (base as u128 * base as u128 % modulus as u128) as u64;
    }
    result
}

pub fn relatively_prime(m: u64, n: u64) -> bool {
    return gcd(m, n) == 1;
}

pub fn gcd(mut m: u64, mut n: u64) -> u64 {
    // Euclid's algorithm.
    while n > 0 {
        let remainder = m % n;
        m = n;
        n = remainder;
    }

    return m;
}

pub fn is_square(m: u64) -> bool {
    let sqrt = (m as f64).sqrt() as u64;

    // f64 only has 53 bits of precision, so for large m the rounded root can be
    // off by one; check the neighbours too, in u128 to avoid overflow.
    for candidate in sqrt.saturating_sub(1)..=sqrt.saturating_add(1) {
        if candidate as u128 * candidate as u128 == m as u128 {
            return true;
        }
    }

    return false;
}

// inefficient implementation
pub fn get_factors(m: u64) -> Vec<u64> {
    let mut vec = Vec::new();
    // Inclusive range: m + 1 overflows for m == u64::MAX.
    for i in 1 ..= m {
        if m % i == 0 {
            vec.push(i)
        }
    }

    return vec;
}

pub fn divides(m: u64, n: u64) -> bool {
    // 0 divides nothing but 0, and n % 0 would panic.
    if m == 0 {
        return n == 0;
    }

    return n % m == 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mod_pow_works() {
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(5, 3, 7), 6);
        assert_eq!(mod_pow(7, 0, 13), 1);
        assert_eq!(mod_pow(4, 13, 1), 0);
        // Would overflow u64 without the u128 intermediate.
        assert_eq!(mod_pow(u64::MAX - 1, 2, u64::MAX), 1);
    }

    #[test]
    fn gcd_works() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(17, 5), 1);
        assert_eq!(gcd(0, 5), 5);
        assert_eq!(gcd(5, 0), 5);
        assert_eq!(gcd(0, 0), 0);
    }

    #[test]
    fn relatively_prime_works() {
        assert!(relatively_prime(9, 28));
        assert!(!relatively_prime(12, 18));
    }

    #[test]
    fn is_square_works() {
        for square in [0u64, 1, 4, 9, 144, 3037000499 * 3037000499] {
            assert!(is_square(square));
        }
        for not_square in [2u64, 3, 8, 99, 3037000499 * 3037000499 - 1, u64::MAX] {
            assert!(!is_square(not_square));
        }
    }

    #[test]
    fn get_factors_works() {
        assert_eq!(get_factors(1), vec![1]);
        assert_eq!(get_factors(12), vec![1, 2, 3, 4, 6, 12]);
        assert_eq!(get_factors(23), vec![1, 23]);
    }

    #[test]
    fn divides_works() {
        assert!(divides(2, 560));
        assert!(!divides(3, 10));
        // Nothing but 0 is a multiple of 0; neither case may panic.
        assert!(divides(0, 0));
        assert!(!divides(0, 7));
    }
}
