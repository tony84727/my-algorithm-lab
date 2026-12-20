pub fn multiply(x: i64, y: i64) -> i64 {
    if x <= 10 || y <= 10 {
        return x * y;
    }
    let ml = digit_length(x).max(digit_length(y));
    let n = ml / 2;
    let half_base = 10_i64.pow(n);
    let a = x / half_base;
    let b = x % half_base;
    let c = y / half_base;
    let d = y % half_base;
    let ac = multiply(a, c);
    let ad = multiply(a, d);
    let bc = multiply(b, c);
    let bd = multiply(b, d);
    half_base * half_base * ac + multiply(half_base, ad + bc) + bd
}

fn digit_length(x: i64) -> u32 {
    x.ilog10() + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::quickcheck;
    use test_case::test_case;

    #[test_case(1234,5678 => 7006652)]
    #[test_case(1,2 => 2)]
    #[test_case(1,200000000000 => 200000000000)]
    fn test_multiply(a: i64, b: i64) -> i64 {
        multiply(a, b)
    }

    quickcheck! {
        fn test_multiply_pbt(a: i64, b: i64) -> bool {
            let m = i64::MAX.isqrt();
            let a = a.rem_euclid(m + 1);
            let b = b.rem_euclid(m + 1);
            multiply(a, b) == a * b
        }
    }
}
