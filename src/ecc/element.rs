use {
    num_bigint::{BigInt, BigUint, ToBigInt},
    num_traits::{Euclid, One, Zero},
    std::{
        fmt::Debug,
        marker::PhantomData,
        ops::{Add, Div, Mul, Neg, Sub},
    },
};

pub trait PrimeField: Debug + PartialEq + Eq + Clone {
    fn prime() -> &'static BigUint;
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct FieldElement<F>
where
    F: PrimeField,
{
    num: BigUint,
    _field: PhantomData<F>,
}

impl<F> FieldElement<F>
where
    F: PrimeField,
{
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
            Self {
                num: BigUint::zero(),
                _field: PhantomData,
            }
        } else {
            let m = F::prime().to_bigint().unwrap() - BigInt::one();
            let exp = exponent.rem_euclid(&m);
            Self {
                num: self.num.modpow(exp.magnitude(), F::prime()),
                _field: PhantomData,
            }
        }
    }

    pub fn pow(&self, exponent: isize) -> Self {
        self.pow_bigint(&BigInt::from(exponent))
    }

    pub fn inverse(&self) -> Self {
        assert!(!self.num.is_zero(), "Zero has no multiplicative inverse.");
        // a^(-1) = a^(p-2)mod p
        let exp = F::prime().to_bigint().unwrap() - BigInt::from(2);
        self.pow_bigint(&exp)
    }

    #[inline]
    pub fn num(&self) -> &BigUint {
        &self.num
    }
}

impl<F> Add for &FieldElement<F>
where
    F: PrimeField,
{
    type Output = FieldElement<F>;

    fn add(self, other: Self) -> Self::Output {
        Self::Output {
            num: (&self.num + &other.num) % F::prime(),
            _field: PhantomData,
        }
    }
}

impl<F> Sub for &FieldElement<F>
where
    F: PrimeField,
{
    type Output = FieldElement<F>;

    fn sub(self, other: Self) -> Self::Output {
        Self::Output {
            num: (&self.num + F::prime() - &other.num) % F::prime(),
            _field: PhantomData,
        }
    }
}

impl<F> Mul for &FieldElement<F>
where
    F: PrimeField,
{
    type Output = FieldElement<F>;

    fn mul(self, other: Self) -> Self::Output {
        Self::Output {
            num: (&self.num * &other.num) % F::prime(),
            _field: PhantomData,
        }
    }
}

impl<F> Div for &FieldElement<F>
where
    F: PrimeField,
{
    type Output = FieldElement<F>;

    fn div(self, other: Self) -> Self::Output {
        assert!(!other.num.is_zero(), "Cannot divide by zero.");

        self * &other.inverse()
    }
}

impl<F> Neg for &FieldElement<F>
where
    F: PrimeField,
{
    type Output = FieldElement<F>;

    fn neg(self) -> Self::Output {
        Self::Output::new(F::prime() - &self.num)
    }
}
