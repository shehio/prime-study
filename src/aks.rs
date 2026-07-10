use crate::common::Kind;

pub fn is_prime(n: u128) -> Kind {
    if n < 2 {
        return Kind::Composite;
    }

    let coefficients = get_binomial(n);
    for i in 1 .. coefficients.len() - 1 {
        if coefficients[i] % n != 0 {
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
    fn composites_and_small_numbers_are_not() {
        for c in [0u128, 1, 4, 9, 78, 100, 561] {
            assert_eq!(is_prime(c), Kind::Composite);
        }
    }
}
