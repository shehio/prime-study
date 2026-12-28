use crate::common::Kind;

// Not the AKS algorithm itself, but the exponential-time criterion it is built on:
// n is prime iff n divides C(n, k) for every 0 < k < n.

// The whole row of n + 1 binomial coefficients is materialised, 16 bytes each, and
// filling it costs O(n^2), so this cannot serve the whole u128 range the signature
// suggests: n = 65_536 already takes a few seconds in release. The ceiling is stated
// here rather than left to (n + 1) as usize, whose wrap made is_prime(2^64) answer
// Prime instead of Composite.
const MAX_N: u128 = 1 << 20;

pub fn is_prime(n: u128) -> Kind {
    if n < 2 {
        return Kind::Composite;
    }

    assert!(n <= MAX_N, "aks::is_prime supports n <= {}, got {}", MAX_N, n);

    let coefficients = get_binomial(n);
    // C(n, 0) and C(n, n) are 1 for every n, so only the interior ones are tested.
    // Taking a saturating count keeps an empty row from underflowing the bound.
    let interior = coefficients.len().saturating_sub(2);
    for &coefficient in coefficients.iter().skip(1).take(interior) {
        if coefficient % n != 0 {
            return Kind::Composite;
        }
    }

    return Kind::Prime;
}

fn get_binomial(n: u128) -> Vec<u128> {
    let len = (n + 1) as usize;
    let mut row = vec![0u128; len];
    row[0] = 1;
    for i in 1..len {
        for j in (1..=i).rev() {
            row[j] = (row[j] + row[j - 1]) % n;
        }
    }

    return row;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn primes_are_prime() {
        for p in [2u128, 3, 5, 7, 23, 97] {
            assert_eq!(is_prime(p), Kind::Prime);
        }
    }

    #[test]
    #[should_panic(expected = "aks::is_prime supports n <=")]
    fn out_of_range_n_is_refused() {
        // n + 1 did not fit in a usize, so the row length wrapped and 2^64,
        // which is plainly composite, came back Prime.
        is_prime(1u128 << 64);
    }

    #[test]
    fn composites_and_small_numbers_are_not() {
        for c in [0u128, 1, 4, 9, 78, 100, 561] {
            assert_eq!(is_prime(c), Kind::Composite);
        }
    }
}
