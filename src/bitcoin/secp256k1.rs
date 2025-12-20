use {
    crate::ecc::{Curve, Field, FieldElement, Point},
    num_bigint::BigUint,
    num_traits::{Num, One},
    std::sync::OnceLock,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S256Field;

impl Field for S256Field {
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct S256Curve;

impl Curve<S256Field> for S256Curve {
    fn a() -> &'static S256FieldElement {
        static A: OnceLock<S256FieldElement> = OnceLock::new();
        A.get_or_init(|| S256FieldElement::new(0_u8.into()))
    }

    fn b() -> &'static S256FieldElement {
        static B: OnceLock<S256FieldElement> = OnceLock::new();
        B.get_or_init(|| S256FieldElement::new(7u8.into()))
    }

    fn g() -> &'static S256Point {
        static G: OnceLock<S256Point> = OnceLock::new();
        G.get_or_init(|| {
            let x = BigUint::from_str_radix(
                "79BE667EF9DCBBAC55A06295CE870B07029BFCDB2DCE28D959F2815B16F81798",
                16,
            )
            .unwrap();
            let y = BigUint::from_str_radix(
                "483ADA7726A3C4655DA4FBFC0E1108A8FD17B448A68554199C47D08FFB10D4B8",
                16,
            )
            .unwrap();
            S256Point::new(S256FieldElement::new(x), S256FieldElement::new(y)).unwrap()
        })
    }

    fn order() -> &'static BigUint {
        static ORDER: OnceLock<BigUint> = OnceLock::new();
        ORDER.get_or_init(|| {
            BigUint::from_str_radix(
                "FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFEBAAEDCE6AF48A03BBFD25E8CD0364141",
                16,
            )
            .unwrap()
        })
    }

    fn cofactor() -> &'static BigUint {
        static COFACTOR: OnceLock<BigUint> = OnceLock::new();
        COFACTOR.get_or_init(BigUint::one)
    }
}

pub type S256Point = Point<S256Field, S256Curve>;
