use {
    super::FieldError,
    num_bigint::{BigInt, BigUint, ToBigInt},
    num_traits::{Euclid, One, Zero},
    std::{
        ops::{Add, Div, Mul, Sub},
        rc::Rc,
        result,
    },
};

type Result<T> = result::Result<T, FieldError>;

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct FieldElement {
    num: BigUint,
    prime: Rc<BigUint>,
}

impl FieldElement {
    pub fn new(n: BigUint, p: BigUint) -> Result<Self> {
        if n >= p {
            Err(FieldError::NumNotInField { num: n, prime: p })
        } else {
            Ok(Self {
                num: n,
                prime: Rc::new(p),
            })
        }
    }

    pub fn pow_bigint(&self, exponent: &BigInt) -> Self {
        if self.num().is_zero() {
            assert!(!exponent.is_zero(), "Zero raised to zero is undefined.");
            assert!(
                exponent > &BigInt::zero(),
                "Zero has no multiplicative inverse."
            );
        }

        let p_minus_1 = self.prime.as_ref() - BigUint::one();
        let exp = exponent.rem_euclid(&p_minus_1.to_bigint().unwrap());

        Self {
            num: self.num.modpow(&exp.to_biguint().unwrap(), &self.prime),
            prime: self.prime.clone(),
        }
    }

    pub fn pow(&self, exponent: i64) -> Self {
        self.pow_bigint(&BigInt::from(exponent))
    }

    /// Returns the multiplicative inverse: a^(-1) = a^(p-2) mod p
    pub fn inverse(&self) -> Self {
        assert!(!self.num.is_zero(), "Zero has no multiplicative inverse.");

        let exp = self.prime.to_bigint().unwrap() - BigInt::from(2);
        self.pow_bigint(&exp)
    }

    #[inline]
    pub fn num(&self) -> &BigUint {
        &self.num
    }

    #[inline]
    pub fn prime(&self) -> &BigUint {
        &self.prime
    }
}

impl Add for &FieldElement {
    type Output = FieldElement;

    fn add(self, other: Self) -> Self::Output {
        assert_eq!(
            self.prime, other.prime,
            "Cannot add two elements in different fields."
        );

        Self::Output {
            num: (&self.num + &other.num) % self.prime.as_ref(),
            prime: self.prime.clone(),
        }
    }
}

impl Add for FieldElement {
    type Output = Self;

    fn add(self, other: Self) -> Self::Output {
        &self + &other
    }
}

impl Add<&Self> for FieldElement {
    type Output = Self;

    fn add(self, other: &Self) -> Self::Output {
        &self + other
    }
}

impl Add<FieldElement> for &FieldElement {
    type Output = FieldElement;

    fn add(self, other: FieldElement) -> Self::Output {
        self + &other
    }
}

impl Sub for &FieldElement {
    type Output = FieldElement;

    fn sub(self, other: Self) -> Self::Output {
        assert_eq!(
            self.prime, other.prime,
            "Cannot subtract two elements in different fields."
        );

        Self::Output {
            num: (&self.num + self.prime.as_ref() - &other.num) % self.prime.as_ref(),
            prime: self.prime.clone(),
        }
    }
}

impl Sub for FieldElement {
    type Output = Self;

    fn sub(self, other: Self) -> Self::Output {
        &self - &other
    }
}

impl Sub<&Self> for FieldElement {
    type Output = Self;

    fn sub(self, other: &Self) -> Self::Output {
        &self - other
    }
}

impl Sub<FieldElement> for &FieldElement {
    type Output = FieldElement;

    fn sub(self, other: FieldElement) -> Self::Output {
        self - &other
    }
}

impl Mul for &FieldElement {
    type Output = FieldElement;

    fn mul(self, other: Self) -> Self::Output {
        assert_eq!(
            self.prime, other.prime,
            "Cannot multiply two elements in different fields."
        );

        Self::Output {
            num: (&self.num * &other.num) % self.prime.as_ref(),
            prime: self.prime.clone(),
        }
    }
}

impl Mul for FieldElement {
    type Output = Self;

    fn mul(self, other: Self) -> Self::Output {
        &self * &other
    }
}

impl Mul<&Self> for FieldElement {
    type Output = Self;

    fn mul(self, other: &Self) -> Self::Output {
        &self * other
    }
}

impl Mul<FieldElement> for &FieldElement {
    type Output = FieldElement;

    fn mul(self, other: FieldElement) -> Self::Output {
        self * &other
    }
}

impl Div for &FieldElement {
    type Output = FieldElement;

    fn div(self, other: Self) -> Self::Output {
        assert_eq!(
            self.prime, other.prime,
            "Cannot divide two elements in different fields."
        );
        assert!(!other.num.is_zero(), "Cannot divide by zero.");

        self * &other.inverse()
    }
}

impl Div for FieldElement {
    type Output = Self;

    fn div(self, other: Self) -> Self::Output {
        &self / &other
    }
}

impl Div<&Self> for FieldElement {
    type Output = Self;

    fn div(self, other: &Self) -> Self::Output {
        &self / other
    }
}

impl Div<FieldElement> for &FieldElement {
    type Output = FieldElement;

    fn div(self, other: FieldElement) -> Self::Output {
        self / &other
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper to create BigUint from u64 for cleaner test code
    fn biguint(n: u64) -> BigUint {
        BigUint::from(n)
    }

    #[test]
    fn test_new_valid_element_zero() {
        let result = FieldElement::new(biguint(0), biguint(7));
        assert!(result.is_ok());

        let a = result.unwrap();
        assert_eq!(a.num, biguint(0));
        assert_eq!(*a.prime, biguint(7));
    }

    #[test]
    fn test_new_valid_element_small_numbers() {
        let result = FieldElement::new(biguint(2), biguint(7));
        assert!(result.is_ok());
    }

    #[test]
    fn test_new_valid_element_prime_minus_one() {
        let result = FieldElement::new(biguint(6), biguint(7));
        assert!(result.is_ok());
    }

    #[test]
    fn test_new_valid_element_large_prime() {
        let result = FieldElement::new(biguint(123456), biguint(2_u64.pow(31) - 1));
        assert!(result.is_ok());
    }

    #[test]
    fn test_new_invalid_element_equal_to_prime() {
        let result = FieldElement::new(biguint(7), biguint(7));
        assert!(result.is_err());

        assert!(matches!(result, Err(FieldError::NumNotInField { .. })));

        let err = result.unwrap_err();
        let FieldError::NumNotInField { num, prime } = err;
        assert_eq!(num, biguint(7));
        assert_eq!(prime, biguint(7));
    }

    #[test]
    fn test_new_invalid_element_greater_than_prime() {
        let result = FieldElement::new(biguint(10), biguint(7));
        assert!(result.is_err());

        let err = result.unwrap_err();
        assert!(matches!(err, FieldError::NumNotInField { .. }));
    }

    #[test]
    fn test_equality_reflexive() {
        let a = FieldElement::new(biguint(5), biguint(13)).unwrap();
        assert_eq!(a, a);
    }

    #[test]
    fn test_equality_symmetric() {
        let a = FieldElement::new(biguint(2), biguint(7)).unwrap();
        let b = FieldElement::new(biguint(2), biguint(7)).unwrap();

        assert_eq!(a, b);
        assert_eq!(b, a);
    }

    #[test]
    fn test_equality_transitivity() {
        let a = FieldElement::new(biguint(5), biguint(13)).unwrap();
        let b = FieldElement::new(biguint(5), biguint(13)).unwrap();
        let c = FieldElement::new(biguint(5), biguint(13)).unwrap();

        assert_eq!(a, b);
        assert_eq!(b, c);
        assert_eq!(a, c);
    }

    #[test]
    fn test_inequality_different_num_same_prime() {
        let a = FieldElement::new(biguint(2), biguint(7)).unwrap();
        let b = FieldElement::new(biguint(3), biguint(7)).unwrap();

        assert_ne!(a, b);
    }

    #[test]
    fn test_inequality_same_num_different_prime() {
        let a = FieldElement::new(biguint(2), biguint(7)).unwrap();
        let b = FieldElement::new(biguint(2), biguint(11)).unwrap();

        assert_ne!(a, b);
    }

    #[test]
    fn test_inequality_different_num_different_prime() {
        let a = FieldElement::new(biguint(2), biguint(7)).unwrap();
        let b = FieldElement::new(biguint(5), biguint(11)).unwrap();

        assert_ne!(a, b);
    }

    #[test]
    fn test_add() {
        let a = FieldElement::new(biguint(11), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(17), biguint(19)).unwrap();
        let c = FieldElement::new(biguint(9), biguint(19)).unwrap();

        assert!(a + b == c);
    }

    #[test]
    #[should_panic(expected = "Cannot add two elements in different fields.")]
    fn test_invalid_add() {
        let a = FieldElement::new(biguint(7), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(8), biguint(11)).unwrap();
        _ = a + b;
    }

    #[test]
    fn test_sub_lhs_greater() {
        let a = FieldElement::new(biguint(11), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(9), biguint(19)).unwrap();
        let c = FieldElement::new(biguint(2), biguint(19)).unwrap();

        assert!(a - b == c);
    }

    #[test]
    fn test_sub_lhs_smaller() {
        let a = FieldElement::new(biguint(6), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(13), biguint(19)).unwrap();
        let c = FieldElement::new(biguint(12), biguint(19)).unwrap();

        assert!(a - b == c);
    }

    #[test]
    #[should_panic(expected = "Cannot subtract two elements in different fields.")]
    fn test_invalid_sub() {
        let a = FieldElement::new(biguint(7), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(8), biguint(11)).unwrap();
        _ = a - b;
    }

    #[test]
    fn test_mul() {
        let a = FieldElement::new(biguint(17), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(8), biguint(19)).unwrap();
        let c = FieldElement::new(biguint(3), biguint(19)).unwrap();

        assert!(a * b == c);
    }

    #[test]
    #[should_panic(expected = "Cannot multiply two elements in different fields.")]
    fn test_invalid_mul() {
        let a = FieldElement::new(biguint(7), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(8), biguint(11)).unwrap();
        _ = a * b;
    }

    #[test]
    fn test_div() {
        let a = FieldElement::new(biguint(2), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(7), biguint(19)).unwrap();
        let c = FieldElement::new(biguint(3), biguint(19)).unwrap();

        assert!(a / b == c);
    }

    #[test]
    #[should_panic(expected = "Cannot divide two elements in different fields.")]
    fn test_invalid_div() {
        let a = FieldElement::new(biguint(7), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(8), biguint(11)).unwrap();
        _ = a / b;
    }

    #[test]
    #[should_panic(expected = "Cannot divide by zero.")]
    fn test_div_by_zero() {
        let a = FieldElement::new(biguint(2), biguint(19)).unwrap();
        let b = FieldElement::new(biguint(0), biguint(19)).unwrap();
        _ = a / b;
    }

    #[test]
    fn test_pow() {
        let a = FieldElement::new(biguint(3), biguint(13)).unwrap();
        let b = FieldElement::new(biguint(1), biguint(13)).unwrap();

        assert!(a.pow(3) == b);
    }

    #[test]
    fn test_negative_pow() {
        let a = FieldElement::new(biguint(7), biguint(13)).unwrap();
        let b = FieldElement::new(biguint(8), biguint(13)).unwrap();

        assert!(a.pow(-3) == b);
    }

    #[test]
    fn test_zero_pow() {
        let a = FieldElement::new(biguint(0), biguint(13)).unwrap();
        let b = FieldElement::new(biguint(0), biguint(13)).unwrap();

        assert!(a.pow(5) == b);
    }

    #[test]
    #[should_panic(expected = "Zero raised to zero is undefined.")]
    fn test_pow_zero_raised_to_zero() {
        let a = FieldElement::new(biguint(0), biguint(13)).unwrap();
        let _ = a.pow(0);
    }

    #[test]
    #[should_panic(expected = "Zero has no multiplicative inverse.")]
    fn test_zero_inverse() {
        let a = FieldElement::new(biguint(0), biguint(13)).unwrap();
        let _ = a.pow(-1);
    }
}
