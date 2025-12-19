use {
    num_bigint::{BigInt, BigUint},
    num_traits::{Euclid, Zero},
    std::{
        fmt::Debug,
        marker::PhantomData,
        ops::{Add, Div, Mul, Neg, Sub},
    },
};

pub trait Field: Debug + PartialEq + Eq {
    fn prime() -> &'static BigUint;
    fn p_minus_1() -> &'static BigUint;
    fn p_minus_1_int() -> &'static BigInt;
    fn p_minus_2() -> &'static BigUint;
    fn p_minus_2_int() -> &'static BigInt;
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct FieldElement<F: Field> {
    num: BigUint,
    _field: PhantomData<F>,
}

impl<F: Field> FieldElement<F> {
    /// Creates a new field element. All inputs are modulo the field prime.
    pub fn new(n: BigUint) -> Self {
        Self {
            num: n % F::prime(),
            _field: PhantomData,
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

        let exp = exponent.rem_euclid(F::p_minus_1_int());

        Self {
            num: self.num.modpow(exp.magnitude(), F::prime()),
            _field: PhantomData,
        }
    }

    pub fn pow(&self, exponent: i64) -> Self {
        self.pow_bigint(&BigInt::from(exponent))
    }

    pub fn inverse(&self) -> Self {
        assert!(!self.num.is_zero(), "Zero has no multiplicative inverse.");

        // a^(-1) = a^(p-2) mod p
        self.pow_bigint(F::p_minus_2_int())
    }

    pub fn num(&self) -> &BigUint {
        &self.num
    }
}

impl<F: Field> Add for &FieldElement<F> {
    type Output = FieldElement<F>;

    fn add(self, other: Self) -> Self::Output {
        Self::Output {
            num: (&self.num + &other.num) % F::prime(),
            _field: PhantomData,
        }
    }
}

impl<F: Field> Sub for &FieldElement<F> {
    type Output = FieldElement<F>;

    fn sub(self, other: Self) -> Self::Output {
        Self::Output {
            num: (&self.num + F::prime() - &other.num) % F::prime(),
            _field: PhantomData,
        }
    }
}

impl<F: Field> Mul for &FieldElement<F> {
    type Output = FieldElement<F>;

    fn mul(self, other: Self) -> Self::Output {
        Self::Output {
            num: (&self.num * &other.num) % F::prime(),
            _field: PhantomData,
        }
    }
}

impl<F: Field> Div for &FieldElement<F> {
    type Output = FieldElement<F>;

    fn div(self, other: Self) -> Self::Output {
        assert!(!other.num.is_zero(), "Cannot divide by zero.");

        self * &other.inverse()
    }
}

impl<F: Field> Neg for &FieldElement<F> {
    type Output = FieldElement<F>;

    fn neg(self) -> Self::Output {
        if self.num.is_zero() {
            Self::Output {
                num: BigUint::zero(),
                _field: PhantomData,
            }
        } else {
            Self::Output {
                num: F::prime() - &self.num,
                _field: PhantomData,
            }
        }
    }
}

// #[cfg(test)]
// mod tests {
//     use {super::*, crate::ecc::test_utils::*};

//     #[test]
//     fn test_element_construction() {
//         let zero = FieldElement::<F13>::new(0u32.into());
//         assert_eq!(zero.num(), &0u32.into());

//         let a = FieldElement::<F13>::new(3u32.into());
//         assert_eq!(a.num(), &3u32.into());

//         let b = FieldElement::<F13>::new(13u32.into());
//         assert_eq!(b.num(), &0u32.into());

//         let c = FieldElement::<F13>::new(20u32.into());
//         assert_eq!(c.num(), &7u32.into());
//     }

//     #[test]
//     fn test_element_addition() {
//         let a = f13_element(3);
//         let b = f13_element(9);
//         let c = f13_element(12);

//         assert_eq!(&a + &b, c);
//         assert_eq!(&a + &b, &b + &a);
//         assert_eq!(&(&a + &b) + &c, &a + &(&b + &c));
//     }

//     #[test]
//     fn test_element_addition_modulo_wrap() {
//         let a = f13_element(12);
//         let b = f13_element(1);
//         let c = f13_element(0);
//         let d = f13_element(11);

//         assert_eq!(&a + &b, c);
//         assert_eq!(&a + &a, d);
//     }

//     #[test]
//     fn test_element_zero_addition() {
//         let a = f13_element(9);
//         let zero = f13_element(0);

//         assert_eq!(&a + &zero, a);
//         assert_eq!(&zero + &a, a);
//     }

//     #[test]
//     fn test_element_subtraction() {
//         let a = f13_element(13);
//         let b = f13_element(3);
//         let c = f13_element(10);

//         assert_eq!(&a - &b, c);
//     }

//     #[test]
//     fn test_element_subtraction_modulo_wrap() {
//         let a = f13_element(12);
//         let b = f13_element(1);
//         let c = f13_element(2);

//         assert_eq!(&b - &a, c);
//     }

//     #[test]
//     fn test_element_zero_subtraction() {
//         let a = f13_element(9);
//         let zero = f13_element(0);
//         let b = f13_element(4);

//         assert_eq!(&a - &zero, a);
//         assert_eq!(&zero - &a, b);
//     }

//     #[test]
//     fn test_element_self_subtraction() {
//         let a = f13_element(9);
//         let zero = f13_element(0);

//         assert_eq!(&a - &a, zero);
//     }

//     #[test]
//     fn test_element_multiplication() {
//         let a = f13_element(3);
//         let b = f13_element(12);
//         let c = f13_element(10);

//         assert_eq!(&a * &b, c);
//         assert_eq!(&a * &b, &b * &a);
//         assert_eq!(&(&a * &b) * &c, &a * &(&b * &c));
//     }

//     #[test]
//     fn test_element_multiplicative_identity() {
//         let a = f13_element(12);
//         let one = f13_element(1);

//         assert_eq!(&a * &one, a);
//         assert_eq!(&one * &a, a);
//     }

//     #[test]
//     fn test_element_zero_multiplication() {
//         let a = f13_element(9);
//         let zero = f13_element(0);

//         assert_eq!(&a * &zero, zero);
//         assert_eq!(&zero * &a, zero);
//     }
// }
