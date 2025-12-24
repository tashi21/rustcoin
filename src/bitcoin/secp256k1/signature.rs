use {
    crate::{
        bitcoin::{S256Curve, secp256k1::error::SignatureError},
        ecc::Curve,
    },
    num_bigint::BigUint,
    num_traits::Zero,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signature {
    r: BigUint,
    s: BigUint,
}

impl Signature {
    pub fn new(r: &BigUint, s: &BigUint) -> Result<Self, SignatureError> {
        if r.is_zero() || r >= S256Curve::order() {
            Err(SignatureError::InvalidScalar("r".into(), r.clone()))
        } else if s.is_zero() || s >= S256Curve::order() {
            Err(SignatureError::InvalidScalar("s".into(), s.clone()))
        } else if s > &(S256Curve::order() >> 1) {
            Err(SignatureError::VulnerableSignature)
        } else {
            Ok(Self {
                r: r.clone(),
                s: s.clone(),
            })
        }
    }

    pub fn der(&self) -> Vec<u8> {
        fn encode_int(value: &BigUint, buf: &mut Vec<u8>) {
            let bytes = value.to_bytes_be();
            let start = bytes.iter().position(|&b| b != 0).unwrap_or(bytes.len());
            let bytes = &bytes[start..];
            // if the highest bit is set, prepend 0x00
            let prepend_zero = matches!(bytes.first(), Some(&b) if b & 0x80 != 0);

            buf.push(0x02);
            buf.push((bytes.len() + if prepend_zero { 1 } else { 0 }) as u8);
            if prepend_zero {
                buf.push(0x00);
            }
            buf.extend_from_slice(bytes);
        }
        let mut result = Vec::with_capacity(72);

        result.push(0x30);
        result.push(0);
        encode_int(&self.r, &mut result);
        encode_int(&self.s, &mut result);
        result[1] = (result.len() - 2) as u8;

        result
    }

    pub fn parse(der: &[u8]) -> Result<Self, SignatureError> {
        if der.len() < 8 {
            return Err(SignatureError::InvalidDer);
        }
        if der[0] != 0x30 {
            return Err(SignatureError::InvalidDer);
        }

        let len = der[1] as usize;
        if len + 2 != der.len() {
            return Err(SignatureError::InvalidDerLen {
                got: der.len(),
                expected: len + 2,
            });
        }

        if der[2] != 0x02 {
            return Err(SignatureError::InvalidDer);
        }

        let r_len = der[3] as usize;
        let r_start = 4;
        let r_end = r_start + r_len;
        if r_end > der.len() {
            return Err(SignatureError::InvalidDer);
        }

        if r_end + 2 > der.len() || der[r_end] != 0x02 {
            return Err(SignatureError::InvalidDer);
        }

        let s_len = der[r_end + 1] as usize;
        let s_start = r_end + 2;
        let s_end = s_start + s_len;
        if s_end > der.len() {
            return Err(SignatureError::InvalidDer);
        }

        if der.len() != 6 + r_len + s_len {
            return Err(SignatureError::InvalidDerLen {
                got: der.len(),
                expected: 6 + r_len + s_len,
            });
        }

        Signature::new(
            &BigUint::from_bytes_be(&der[r_start..r_end]),
            &BigUint::from_bytes_be(&der[s_start..s_end]),
        )
    }

    #[inline]
    pub fn r(&self) -> &BigUint {
        &self.r
    }

    #[inline]
    pub fn s(&self) -> &BigUint {
        &self.s
    }
}
