use hex::encode;

use {
    super::{S256Curve, S256Point, Signature},
    crate::{
        bitcoin::{
            secp256k1::error::PrivateKeyError,
            utils::{HmacSha256, biguint_to_32bytes, encode_base58_checksum},
        },
        ecc::Curve,
    },
    hmac::Mac,
    num_bigint::BigUint,
    num_traits::{One, Zero},
};

#[derive(Debug)]
pub struct PrivateKey {
    secret: BigUint,
    point: S256Point,
}

impl PrivateKey {
    pub fn new(secret: BigUint) -> Result<Self, PrivateKeyError> {
        if secret.is_zero() || &secret >= S256Curve::order() {
            return Err(PrivateKeyError::InvalidSecret(secret));
        }

        Ok(Self {
            point: &secret * S256Curve::g(),
            secret,
        })
    }

    pub fn hex(&self) -> String {
        encode(self.secret.to_bytes_be())
    }

    #[inline]
    pub fn secret(&self) -> &BigUint {
        &self.secret
    }

    #[inline]
    pub fn point(&self) -> &S256Point {
        &self.point
    }

    fn generate_k(&self, z: &BigUint) -> BigUint {
        let mut k = [0u8; 32];
        let mut v = [1u8; 32];

        let z_bytes = if z > S256Curve::order() {
            biguint_to_32bytes(&(z - S256Curve::order()))
        } else {
            biguint_to_32bytes(z)
        };
        let secret_bytes = biguint_to_32bytes(&self.secret);

        let mut mac = HmacSha256::new_from_slice(&k).unwrap();
        mac.update(&v);
        mac.update(&[0x00]);
        mac.update(&secret_bytes);
        mac.update(&z_bytes);
        k.copy_from_slice(&mac.finalize().into_bytes());

        let mut mac = HmacSha256::new_from_slice(&k).unwrap();
        mac.update(&v);
        v.copy_from_slice(&mac.finalize().into_bytes());

        let mut mac = HmacSha256::new_from_slice(&k).unwrap();
        mac.update(&v);
        mac.update(&[0x01]);
        mac.update(&secret_bytes);
        mac.update(&z_bytes);
        k.copy_from_slice(&mac.finalize().into_bytes());

        let mut mac = HmacSha256::new_from_slice(&k).unwrap();
        mac.update(&v);
        v.copy_from_slice(&mac.finalize().into_bytes());

        loop {
            let mut mac = HmacSha256::new_from_slice(&k).unwrap();
            mac.update(&v);
            v.copy_from_slice(&mac.finalize().into_bytes());

            let candidate = BigUint::from_bytes_be(&v);

            if candidate >= BigUint::one() && &candidate < S256Curve::order() {
                return candidate;
            }

            let mut mac = HmacSha256::new_from_slice(&k).unwrap();
            mac.update(&v);
            mac.update(&[0x00]);
            k.copy_from_slice(&mac.finalize().into_bytes());

            let mut mac = HmacSha256::new_from_slice(&k).unwrap();
            mac.update(&v);
            v.copy_from_slice(&mac.finalize().into_bytes());
        }
    }

    pub fn sign(&self, z: &BigUint) -> Signature {
        let k = self.generate_k(z);
        let r = match &k * S256Curve::g() {
            S256Point::Coordinate { x, .. } => x.num() % S256Curve::order(),
            S256Point::Infinity(_) => unreachable!("k*G cannot be the infinity point."),
        };
        let k_inv = k.modinv(S256Curve::order()).unwrap();
        let s = ((z + &r * &self.secret) * k_inv) % S256Curve::order();

        if s > S256Curve::order() >> 1 {
            Signature::new(&r, &(S256Curve::order() - s)).unwrap()
        } else {
            Signature::new(&r, &s).unwrap()
        }
    }

    pub fn wif(&self, compressed: bool, testnet: bool) -> String {
        let secret = biguint_to_32bytes(self.secret());
        let prefix = if testnet { 0xef } else { 0x80 };
        let mut data = Vec::with_capacity(if compressed { 34 } else { 33 });
        data.push(prefix);
        data.extend_from_slice(&secret);

        if compressed {
            data.push(0x01);
        }
        encode_base58_checksum(&data)
    }
}
