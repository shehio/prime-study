mod miller_rabin;
mod common;
mod fermat;
mod carmichael;
mod korselt;
mod aks;

use crate::miller_rabin::is_composite;
use crate::fermat::is_prime;
use crate::carmichael::is_carmichael;
use crate::korselt::is_carmichael as is_korselt_carmichael;
use crate::aks::is_prime as is_aks_prime;
use crate::common::{divides, gcd, get_factors, is_square, relatively_prime};

fn main() {
    println!("{}", is_composite(23, 2));
    println!("{}", is_prime(23, 2));
    println!("{}", is_prime(1, 2));

    // 561 is a Carmichael number: every base coprime to it is a Fermat liar, so
    // the Fermat test only unmasks it by picking a base that shares a factor with it.
    // With one round this often prints ProbablyPrime; with many rounds, Composite.
    println!("{}", is_prime(561, 1));
    println!("{}", is_prime(561, 561));

    println!("{}", is_carmichael(561));

    println!("{}", is_square(9));
    println!("{}", is_square(23));


    println!("{:?}", get_factors(23));
    println!("{:?}", get_factors(9));
    println!("{:?}", get_factors(120));


    println!("{}", is_korselt_carmichael(120));

    println!("{}", gcd(12, 18));
    println!("{}", relatively_prime(9, 28));

    println!("{}", divides(2, 560));
    println!("{}", is_korselt_carmichael(561));

    println!("{}", is_aks_prime(97));
    println!("{}", is_aks_prime(78));
    println!("{}", is_aks_prime(23));
}
