use crate::common::Kind;

pub fn is_prime(n: u128) -> Kind {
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
