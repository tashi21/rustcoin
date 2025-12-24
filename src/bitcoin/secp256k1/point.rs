use {
    super::{S256Field, S256FieldElement, Signature},
    crate::{
        bitcoin::{
            secp256k1::error::SerialisationError,
            utils::{biguint_to_32bytes, encode_base58_checksum, hash160},
        },
        ecc::{Curve, Point, PrimeField},
    },
    num_bigint::BigUint,
    num_traits::{Num, One, Zero},
    std::sync::OnceLock,
};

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

impl S256Point {
    pub fn verify(&self, z: &BigUint, signature: Signature) -> bool {
        match self {
            S256Point::Infinity(_) => false,
            S256Point::Coordinate { .. } => {
                let s_inv = signature.s().modinv(S256Curve::order()).unwrap();
                let u = (z * &s_inv) % S256Curve::order();
                let v = (signature.r() * &s_inv) % S256Curve::order();

                match &(&u * S256Curve::g()) + &(&v * self) {
                    S256Point::Coordinate { x, .. } => {
                        &(x.num() % S256Curve::order()) == signature.r()
                    }
                    S256Point::Infinity(_) => false,
                }
            }
        }
    }

    pub fn sec(&self, compressed: bool) -> Result<Vec<u8>, SerialisationError> {
        match self {
            S256Point::Coordinate { x, y, .. } => {
                if compressed {
                    let mut result = Vec::with_capacity(33);
                    if y.num() & BigUint::one() == BigUint::zero() {
                        result.push(0x02);
                    } else {
                        result.push(0x03);
                    }
                    result.extend_from_slice(&biguint_to_32bytes(x.num()));

                    Ok(result)
                } else {
                    let mut result = Vec::with_capacity(65);
                    result.push(0x04);
                    result.extend_from_slice(&biguint_to_32bytes(x.num()));
                    result.extend_from_slice(&biguint_to_32bytes(y.num()));

                    Ok(result)
                }
            }
            S256Point::Infinity(_) => Err(SerialisationError::CannotSerialiseInf),
        }
    }

    pub fn parse(sec: &[u8]) -> Result<S256Point, SerialisationError> {
        match sec {
            [0x04, ..] => {
                if sec.len() != 65 {
                    return Err(SerialisationError::InvalidLength(65, sec.len()));
                }

                let x = BigUint::from_bytes_be(&sec[1..33]);
                let y = BigUint::from_bytes_be(&sec[33..]);

                match S256Point::new(S256FieldElement::new(x), S256FieldElement::new(y)) {
                    Ok(point) => Ok(point),
                    Err(_) => Err(SerialisationError::InvalidInput),
                }
            }
            [0x02 | 0x03, ..] => {
                if sec.len() != 33 {
                    return Err(SerialisationError::InvalidLength(33, sec.len()));
                }

                let is_even = sec[0] == 0x02;
                let x = S256FieldElement::new(BigUint::from_bytes_be(&sec[1..]));

                let alpha = &x.pow(3) + S256Curve::b();
                let beta = alpha.sqrt().ok_or(SerialisationError::InvalidInput)?;

                let even_beta;
                let odd_beta;

                if beta.num() & BigUint::one() == BigUint::zero() {
                    odd_beta = S256FieldElement::new(S256Field::prime() - beta.num());
                    even_beta = beta;
                } else {
                    even_beta = S256FieldElement::new(S256Field::prime() - beta.num());
                    odd_beta = beta;
                }

                match S256Point::new(x, if is_even { even_beta } else { odd_beta }) {
                    Ok(point) => Ok(point),
                    Err(_) => Err(SerialisationError::InvalidInput),
                }
            }
            &[x, ..] => Err(SerialisationError::InvalidPrefix(x)),
            [] => Err(SerialisationError::InvalidInput),
        }
    }

    pub fn address(&self, compressed: bool, testnet: bool) -> Result<String, SerialisationError> {
        let hash = hash160(&self.sec(compressed)?);
        let prefix = if testnet { 0x6f } else { 0x00 };
        let mut data = Vec::with_capacity(21);
        data.push(prefix);
        data.extend_from_slice(&hash);
        Ok(encode_base58_checksum(&data))
    }
}
