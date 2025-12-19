mod element;
mod error;
mod point;

pub use {
    element::FieldElement,
    error::{EccError, PointError},
};

// Test utilities only compiled during testing
// #[cfg(test)]
// pub(crate) mod test_utils {
//     use crate::FieldElement;

//     use {
//         super::element::Field,
//         lazy_static::lazy_static,
//         num_bigint::{BigInt, BigUint},
//     };

//     /// Helper to create BigUint from u64.
//     pub fn biguint(n: u64) -> BigUint {
//         BigUint::from(n)
//     }

//     /// Helper to create BigInt from i64.
//     pub fn bigint(n: i64) -> BigInt {
//         BigInt::from(n)
//     }

//     #[derive(Debug, PartialEq, Eq)]
//     pub struct F13;

//     // Lazy-initialize all constants at runtime
//     lazy_static! {
//         static ref PRIME_F13: BigUint = BigUint::from(13u8);
//         static ref P_MINUS_1_F13: BigUint = &*PRIME_F13 - 1u8;
//         static ref P_MINUS_2_F13: BigUint = &*PRIME_F13 - 2u8;
//         static ref P_MINUS_1_INT_F13: BigInt = BigInt::from(PRIME_F13.clone()) - 1;
//         static ref P_MINUS_2_INT_F13: BigInt = BigInt::from(PRIME_F13.clone()) - 2;
//     }

//     impl Field for F13 {
//         fn prime() -> &'static BigUint {
//             &PRIME_F13
//         }
//         fn p_minus_1() -> &'static BigUint {
//             &P_MINUS_1_F13
//         }
//         fn p_minus_2() -> &'static BigUint {
//             &P_MINUS_2_F13
//         }
//         fn p_minus_1_int() -> &'static BigInt {
//             &P_MINUS_1_INT_F13
//         }
//         fn p_minus_2_int() -> &'static BigInt {
//             &P_MINUS_2_INT_F13
//         }
//     }

//     pub fn f13_element(num: u128) -> FieldElement<F13> {
//         FieldElement::<F13>::new(num.into())
//     }
// }
