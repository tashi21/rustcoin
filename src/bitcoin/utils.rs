use {
    hmac::Hmac,
    num_bigint::BigUint,
    num_traits::ToPrimitive,
    num_traits::Zero,
    ripemd::Ripemd160,
    sha1::Sha1,
    sha2::{Digest, Sha256},
    std::io::{Read, Result},
};

pub type HmacSha256 = Hmac<Sha256>;

pub fn hash256(data: &[u8]) -> [u8; 32] {
    let hash = Sha256::digest(Sha256::digest(data));
    let mut out = [0u8; 32];
    out.copy_from_slice(&hash);
    out
}

pub fn hash160(data: &[u8]) -> [u8; 20] {
    let hash = Ripemd160::digest(Sha256::digest(data));
    let mut out = [0u8; 20];
    out.copy_from_slice(&hash);
    out
}

pub fn ripemd160(data: &[u8]) -> [u8; 20] {
    let hash = Ripemd160::digest(data);
    let mut out = [0u8; 20];
    out.copy_from_slice(&hash);
    out
}

pub fn sha1(data: &[u8]) -> [u8; 20] {
    let hash = Sha1::digest(data);
    let mut out = [0u8; 20];
    out.copy_from_slice(&hash);
    out
}

pub fn sha256(data: &[u8]) -> [u8; 32] {
    let hash = Sha1::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&hash);
    out
}

pub fn biguint_to_32bytes(n: &BigUint) -> [u8; 32] {
    let bytes = n.to_bytes_be();
    let mut out = [0u8; 32];

    if bytes.len() > 32 {
        out.copy_from_slice(&bytes[bytes.len() - 32..]);
    } else {
        out[32 - bytes.len()..].copy_from_slice(&bytes);
    }

    out
}

const BASE58_ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
pub fn encode_base58(bytes: &[u8]) -> String {
    let leading_zeros = bytes.iter().take_while(|&&b| b == 0).count();

    let mut num = BigUint::from_bytes_be(bytes);
    let mut result = Vec::new();

    let base = BigUint::from(58u8);
    while !num.is_zero() {
        let remainder = &num % &base;
        num /= &base;
        result.push(BASE58_ALPHABET[remainder.to_usize().unwrap()]);
    }

    for _ in 0..leading_zeros {
        result.push(BASE58_ALPHABET[0]);
    }
    result.reverse();
    String::from_utf8(result).unwrap()
}

pub fn encode_base58_checksum(data: &[u8]) -> String {
    let checksum = &hash256(data)[..4];
    let mut buf = Vec::with_capacity(data.len() + 4);
    buf.extend_from_slice(data);
    buf.extend_from_slice(checksum);
    encode_base58(&buf)
}

pub fn read_varint<R: Read>(reader: &mut R) -> Result<u64> {
    let mut varint_bytes = [0u8; 1];
    reader.read_exact(&mut varint_bytes)?;
    match varint_bytes[0] {
        0xfd => {
            let mut varint_bytes = [0u8; 2];
            reader.read_exact(&mut varint_bytes)?;
            Ok(u16::from_le_bytes(varint_bytes) as u64)
        }
        0xfe => {
            let mut varint_bytes = [0u8; 4];
            reader.read_exact(&mut varint_bytes)?;
            Ok(u32::from_le_bytes(varint_bytes) as u64)
        }
        0xff => {
            let mut varint_bytes = [0u8; 8];
            reader.read_exact(&mut varint_bytes)?;
            Ok(u64::from_le_bytes(varint_bytes))
        }
        x => Ok(x as u64),
    }
}

pub fn encode_varint(num: u64) -> Vec<u8> {
    match num {
        0..0xfd => vec![num as u8],
        0xfd..0x10_000 => {
            let mut v = Vec::with_capacity(3);
            v.push(0xfd);
            v.extend_from_slice(&(num as u16).to_le_bytes());
            v
        }
        0x10_000..0x100_000_000 => {
            let mut v = Vec::with_capacity(5);
            v.push(0xfe);
            v.extend_from_slice(&(num as u32).to_le_bytes());
            v
        }
        _ => {
            let mut v = Vec::with_capacity(9);
            v.push(0xff);
            v.extend_from_slice(&num.to_le_bytes());
            v
        }
    }
}

pub fn encode_num(num: i64) -> Vec<u8> {
    let mut result = Vec::new();

    if num == 0 {
        return result;
    }

    let mut abs_num = num.unsigned_abs();
    while abs_num > 0 {
        result.push((abs_num & 0xff) as u8);
        abs_num >>= 8;
    }

    if result.last().unwrap() & 0x80 != 0 {
        if num < 0 {
            result.push(0x80);
        } else {
            result.push(0x00);
        }
    } else if num < 0 {
        let last = result.last_mut().unwrap();
        *last |= 0x80;
    }

    result
}

pub fn decode_num(element: &[u8]) -> i64 {
    let mut result: i64 = 0;
    if element.is_empty() {
        return result;
    }

    let last = *element.last().unwrap();
    let negative = (last & 0x80) != 0;
    if negative {
        result = (last & 0x7f) as i64;
    } else {
        result = last as i64;
    }

    for &b in element[..element.len() - 1].iter().rev() {
        result <<= 8;
        result |= b as i64;
    }

    if negative { -result } else { result }
}
