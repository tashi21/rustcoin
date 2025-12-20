use num_bigint::BigUint;

use {
    super::{
        element::{Field, FieldElement},
        error::PointError,
    },
    num_traits::{One, Zero},
    std::{
        fmt::Debug,
        marker::PhantomData,
        ops::{Add, Mul, Neg},
    },
};

pub trait Curve<F>: Debug + PartialEq + Eq + Clone
where
    F: Field + 'static,
{
    fn a() -> &'static FieldElement<F>;
    fn b() -> &'static FieldElement<F>;
    fn g() -> &'static Point<F, Self>;
    fn order() -> &'static BigUint;
    fn cofactor() -> &'static BigUint;
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub enum Point<F, C>
where
    F: Field + 'static,
    C: Curve<F>,
{
    Coordinate {
        x: FieldElement<F>,
        y: FieldElement<F>,
        _curve: PhantomData<C>,
    },
    Infinity(PhantomData<C>),
}

impl<F, C> Point<F, C>
where
    F: Field + 'static,
    C: Curve<F>,
{
    pub fn new(x: FieldElement<F>, y: FieldElement<F>) -> Result<Self, PointError> {
        let n = &(C::a() * &x) + C::b();
        if y.pow(2) != &x.pow(3) + &n {
            Err(PointError::NotOnCurve {
                x: x.num().to_string(),
                y: y.num().to_string(),
                a: C::a().num().to_string(),
                b: C::b().num().to_string(),
                p: F::prime().to_string(),
            })
        } else {
            Ok(Self::Coordinate {
                x,
                y,
                _curve: PhantomData,
            })
        }
    }

    /// Returns the point at infinity.
    pub fn infinity() -> Self {
        Self::Infinity(PhantomData)
    }

    /// Returns true if the point is the point at infinity.
    pub fn is_infinity(&self) -> bool {
        matches!(self, Self::Infinity(_))
    }

    pub fn is_in_prime_subgroup(&self) -> bool {
        (C::order() * self).is_infinity()
    }

    pub fn clear_cofactor(&self) -> Self {
        C::cofactor() * self
    }
}

impl<F, C> Add for &Point<F, C>
where
    F: Field + 'static,
    C: Curve<F>,
{
    type Output = Point<F, C>;

    fn add(self, other: Self) -> Self::Output {
        match (self, other) {
            (Point::Infinity(_), _) => other.clone(),
            (_, Point::Infinity(_)) => self.clone(),
            (Point::Coordinate { x: x1, y: y1, .. }, Point::Coordinate { x: x2, y: y2, .. })
                if x1 == x2 && y1 != y2 =>
            {
                Point::infinity()
            }

            (Point::Coordinate { x: x1, y: y1, .. }, Point::Coordinate { x: x2, y: y2, .. })
                if x1 == x2 && y1 == y2 =>
            {
                if y1.num().is_zero() {
                    Point::infinity()
                } else {
                    let s =
                        &(&(&x1.pow(2) * &FieldElement::new(3u32.into())) + C::a()) / &(y1 + y1);
                    let x3 = &(&s.pow(2) - x1) - x1;
                    let y3 = &(&s * &(x1 - &x3)) - y1;

                    Point::Coordinate {
                        x: x3,
                        y: y3,
                        _curve: PhantomData,
                    }
                }
            }
            (Point::Coordinate { x: x1, y: y1, .. }, Point::Coordinate { x: x2, y: y2, .. }) => {
                let s = &(y2 - y1) / &(x2 - x1);
                let x3 = &(&s.pow(2) - x1) - x2;
                let y3 = &(&s * &(x1 - &x3)) - y1;

                Point::Coordinate {
                    x: x3,
                    y: y3,
                    _curve: PhantomData,
                }
            }
        }
    }
}

impl<F, C> Mul<&Point<F, C>> for &BigUint
where
    F: Field + 'static,
    C: Curve<F>,
{
    type Output = Point<F, C>;

    fn mul(self, other: &Point<F, C>) -> Self::Output {
        let mut coefficient = self % C::order();
        let mut current = other.clone();
        let mut result = Point::infinity();

        while !coefficient.is_zero() {
            if (&coefficient & BigUint::one()) == BigUint::one() {
                result = &result + &current;
            }
            current = &current + &current;
            coefficient >>= 1;
        }

        result
    }
}

impl<F, C> Neg for &Point<F, C>
where
    F: Field + 'static,
    C: Curve<F>,
{
    type Output = Point<F, C>;

    fn neg(self) -> Self::Output {
        match self {
            Point::Infinity(_) => Point::infinity(),
            Point::Coordinate { x, y, .. } => Point::Coordinate {
                x: x.clone(),
                y: -y,
                _curve: PhantomData,
            },
        }
    }
}

// #[cfg(test)]
// mod tests {
//     use {
//         super::*,
//         num_bigint::{BigInt, BigUint},
//         std::str::FromStr,
//     };

//     #[derive(Debug, PartialEq, Eq, Clone)]
//     struct TestField;

//     impl Field for TestField {
//         fn prime() -> &'static BigUint {
//             static P: std::sync::LazyLock<BigUint> =
//                 std::sync::LazyLock::new(|| BigUint::from_str("223").unwrap());
//             &P
//         }

//         fn p_minus_1() -> &'static BigUint {
//             static P_MINUS_1: std::sync::LazyLock<BigUint> =
//                 std::sync::LazyLock::new(|| BigUint::from_str("222").unwrap());
//             &P_MINUS_1
//         }

//         fn p_minus_1_int() -> &'static BigInt {
//             static P_MINUS_1_INT: std::sync::LazyLock<BigInt> =
//                 std::sync::LazyLock::new(|| BigInt::from_str("222").unwrap());
//             &P_MINUS_1_INT
//         }

//         fn p_minus_2() -> &'static BigUint {
//             static P_MINUS_2: std::sync::LazyLock<BigUint> =
//                 std::sync::LazyLock::new(|| BigUint::from_str("221").unwrap());
//             &P_MINUS_2
//         }

//         fn p_minus_2_int() -> &'static BigInt {
//             static P_MINUS_2_INT: std::sync::LazyLock<BigInt> =
//                 std::sync::LazyLock::new(|| BigInt::from_str("221").unwrap());
//             &P_MINUS_2_INT
//         }
//     }

//     #[derive(Debug, PartialEq, Eq, Clone)]
//     struct TestCurve;

//     impl Curve<TestField> for TestCurve {
//         fn a() -> &'static FieldElement<TestField> {
//             static A: std::sync::LazyLock<FieldElement<TestField>> =
//                 std::sync::LazyLock::new(|| FieldElement::<TestField>::new(BigUint::from(0u32)));
//             &A
//         }

//         fn b() -> &'static FieldElement<TestField> {
//             static B: std::sync::LazyLock<FieldElement<TestField>> =
//                 std::sync::LazyLock::new(|| FieldElement::<TestField>::new(BigUint::from(7u32)));
//             &B
//         }

//         fn order() -> &'static BigUint {
//             BigUint::zero()
//         }
//     }

//     #[test]
//     fn test_point_on_curve() {
//         let x = FieldElement::<TestField>::new(BigUint::from(192u32));
//         let y = FieldElement::<TestField>::new(BigUint::from(105u32));

//         let point = Point::<TestField, TestCurve>::new(x, y);
//         assert!(point.is_ok());
//     }

//     #[test]
//     fn test_point_not_on_curve() {
//         let x = FieldElement::<TestField>::new(BigUint::from(200u32));
//         let y = FieldElement::<TestField>::new(BigUint::from(119u32));

//         let point = Point::<TestField, TestCurve>::new(x, y);
//         assert!(point.is_err());
//     }

//     #[test]
//     fn test_point_addition() {
//         let x = FieldElement::<TestField>::new(BigUint::from(192u32));
//         let y = FieldElement::<TestField>::new(BigUint::from(105u32));
//         let point1 = Point::<TestField, TestCurve>::new(x, y).unwrap();

//         let x = FieldElement::<TestField>::new(BigUint::from(17u32));
//         let y = FieldElement::<TestField>::new(BigUint::from(56u32));
//         let point2 = Point::<TestField, TestCurve>::new(x, y).unwrap();

//         let x = FieldElement::<TestField>::new(BigUint::from(170u32));
//         let y = FieldElement::<TestField>::new(BigUint::from(142u32));
//         let point3 = Point::<TestField, TestCurve>::new(x, y).unwrap();

//         assert_eq!(&point1 + &point2, point3);
//     }
// }
