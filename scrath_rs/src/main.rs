fn main() {
    is_prime(28);
    gcd(8, 2);
}

fn is_prime(n: u32) -> bool {
    // TODO: return true only if n is prime.
    if n < 2 {
        return false;
    }
    for i in 2..n {
        if n % i == 0 {
            return false;
        }
    }
    true
}

fn gcd(a: u32, b: u32) -> u32 {
    // TODO: return the greatest common divisor of a and b.
    // (You will need to make the parameters mutable.)
    fn get_high(a: u32, b: u32) -> u32 {
        if a > b {
            return a;
        } else {
             return b;
        }
    }

    let hno: u32 = get_high(a, b);
    let mut divisibles = vec![1];

    for i in 2..hno: u32 {
        if a % i == 0 && b % i == 0 {
           divisible.push(i);
        }
    }
}
           