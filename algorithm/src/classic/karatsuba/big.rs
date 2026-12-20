#[derive(Clone)]
struct BigInteger {
    digits: Vec<u8>,
}

#[derive(Debug)]
enum ParseError {
    InvalidCharacter(#[allow(dead_code)] char),
}

impl BigInteger {
    fn parse(x: &str) -> Result<Self, ParseError> {
        let mut digits = vec![];
        for c in x.chars() {
            let Some(parsed) = c.to_digit(10) else {
                return Err(ParseError::InvalidCharacter(c));
            };
            let mut carry = parsed as u16;
            for d in digits.iter_mut() {
                let out = *d as u16 * 10 + carry;
                *d = out as u8;
                carry = out >> 8;
            }
            if carry != 0 {
                digits.push(carry as u8);
            }
        }
        Ok(Self { digits })
    }

    fn add(&self, other: &Self) -> Self {
        let mut digits = self.digits.clone();
        let mut carry = 0_u16;
        let m = digits.len().max(other.digits.len());
        for i in 0..m {
            let out = digits.get(i).copied().unwrap_or_default() as u16
                + other.digits.get(i).copied().unwrap_or_default() as u16
                + carry;
            carry = out >> 8;
            if i >= digits.len() {
                digits.push(out as u8);
                continue;
            }
            digits[i] = out as u8;
        }
        if carry != 0 {
            digits.push(carry as u8);
        }
        BigInteger { digits }
    }

    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    fn partition(&self, pivot: usize) -> (BigInteger, BigInteger) {
        let mut digits = self.digits.clone();
        if pivot > digits.len() {
            return (BigInteger { digits: Vec::new() }, BigInteger { digits });
        }
        let high = digits.split_off(pivot);
        (BigInteger { digits: high }, BigInteger { digits })
    }

    fn shift(&self, c: usize) -> Self {
        if self.is_zero() {
            return self.clone();
        }
        let mut shifted = vec![0; c];
        shifted.extend_from_slice(&self.digits);
        BigInteger { digits: shifted }
    }

    fn multiply(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return BigInteger {
                digits: Default::default(),
            };
        }
        if self.digits.len() == 1 && other.digits.len() == 1 {
            let mut sum = self.digits[0] as u16;
            sum *= other.digits[0] as u16;
            if sum >= 256 {
                return BigInteger {
                    digits: vec![sum as u8, (sum >> 8) as u8],
                };
            } else {
                return BigInteger {
                    digits: vec![sum as u8],
                };
            }
        }
        let n = self.digits.len().max(other.digits.len());
        let m = n / 2;
        let (a, b) = self.partition(m);
        let (c, d) = other.partition(m);
        let ac = a.multiply(&c);
        let ad = a.multiply(&d);
        let bc = b.multiply(&c);
        let bd = b.multiply(&d);
        ac.shift(2 * m).add(&ad.add(&bc).shift(m)).add(&bd)
    }

    fn into_decimal(self) -> String {
        let Self { mut digits } = self;
        if digits.is_empty() {
            return String::from("0");
        }
        let mut out = Vec::new();

        while !digits.is_empty() {
            let mut remainder = 0_u16;
            let count = digits.len();
            let mut p = count;
            for (i, d) in digits.iter_mut().rev().enumerate() {
                remainder = (remainder << 8) + *d as u16;
                *d = (remainder / 10) as u8;
                remainder %= 10;
                if *d != 0 && p == count {
                    p = i;
                }
            }
            for _ in 0..p {
                digits.pop();
            }
            out.push((b'0' + remainder as u8) as char);
        }
        out.into_iter().rev().collect()
    }
}

pub fn multiply(x: &str, y: &str) -> String {
    let x = BigInteger::parse(x).unwrap();
    let y = BigInteger::parse(y).unwrap();
    if x.is_zero() || y.is_zero() {
        return String::from("0");
    }
    x.multiply(&y).into_decimal()
}

#[cfg(test)]
mod tests {
    use super::*;
    use quickcheck::{TestResult, quickcheck};
    use test_case::test_case;

    #[test_case("0" => vec![])]
    #[test_case("255" => vec![255])]
    #[test_case("256" => vec![0, 1])]
    #[test_case("1234" => vec![210, 4])]
    #[test_case("65536" => vec![0, 0, 1])]
    fn test_parse(x: &str) -> Vec<u8> {
        BigInteger::parse(x).unwrap().digits
    }

    quickcheck! {
        fn test_big_int(a: u128) -> bool {
            let expected = a.to_string();
            BigInteger::parse(&expected).unwrap().into_decimal() == expected
        }
    }

    quickcheck! {
        fn test_add(a: u64, b: u64) -> TestResult {
            let Some(expected) = a.checked_add(b) else {
                return TestResult::discard();
            };
            let expected = expected.to_string();
            let ba = BigInteger::parse(&a.to_string()).unwrap();
            let bb = BigInteger::parse(&b.to_string()).unwrap();
            TestResult::from_bool(expected == ba.add(&bb).into_decimal())
        }
    }

    #[test_case("1", "2" => "2")]
    #[test_case("256", "1" => "256")]
    #[test_case("1", "256" => "256")]
    fn test_multiply_base(a: &str, b: &str) -> String {
        multiply(a, b)
    }

    quickcheck! {
        fn test_multiply(a: u64, b: u64) -> bool {
            let expected = (u128::from(a) * u128::from(b)).to_string();
            multiply(&a.to_string(), &b.to_string()) == expected
        }
    }
}
