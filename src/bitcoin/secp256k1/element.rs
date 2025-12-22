use {
    crate::ecc::{FieldElement, PrimeField},
    num_bigint::{BigUint, ToBigInt},
    num_traits::{Num, One},
    std::sync::OnceLock,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S256Field;

impl PrimeField for S256Field {
    fn prime() -> &'static BigUint {
        static P: OnceLock<BigUint> = OnceLock::new();
        P.get_or_init(|| {
            BigUint::from_str_radix(
                "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEFFFFFC2F",
                16,
            )
            .unwrap()
        })
    }
}

pub type S256FieldElement = FieldElement<S256Field>;

impl S256FieldElement {
    pub fn sqrt(&self) -> Option<Self> {
        let exp = (S256Field::prime() + BigUint::one()).to_bigint().unwrap() >> 2;
        let candidate = self.pow_bigint(&exp);

        if &(&candidate * &candidate) == self {
            Some(candidate)
        } else {
            None
        }
    }
}
