use {
    super::ecc_helpers::big_uint,
    num_bigint::BigUint,
    rand::{Rng, thread_rng},
    rustcoin::bitcoin::*,
};

pub fn element(num: &str, radix: u32) -> S256FieldElement {
    S256FieldElement::new(big_uint(num, radix))
}

pub fn point(x: &str, y: &str, radix: u32) -> S256Point {
    S256Point::new(element(x, radix), element(y, radix)).unwrap()
}

pub fn signature(r: &str, s: &str, radix: u32) -> Signature {
    Signature::new(&big_uint(r, radix), &big_uint(s, radix)).unwrap()
}

pub fn random(min: &BigUint, max: &BigUint) -> BigUint {
    let mut rng = thread_rng();
    rng.gen_range(min.clone()..=max.clone())
}
