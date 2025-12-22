use {
    super::{
        element::{FieldElement, PrimeField},
        error::PointError,
    },
    num_bigint::BigUint,
    num_traits::{One, Zero},
    std::{
        fmt::Debug,
        marker::PhantomData,
        ops::{Add, Mul, Neg},
    },
};

pub trait Curve<F>: Debug + PartialEq + Eq + Clone
where
    F: PrimeField + 'static,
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
    F: PrimeField + 'static,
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
    F: PrimeField + 'static,
    C: Curve<F>,
{
    pub fn new(x: FieldElement<F>, y: FieldElement<F>) -> Result<Self, PointError> {
        let rhs = &(&x.pow(3) + &(C::a() * &x)) + C::b();
        if y.pow(2) != rhs {
            Err(PointError::NotOnCurve {
                x: x.num().clone(),
                y: y.num().clone(),
                a: C::a().num().clone(),
                b: C::b().num().clone(),
                p: F::prime().clone(),
            })
        } else {
            Ok(Self::Coordinate {
                x,
                y,
                _curve: PhantomData,
            })
        }
    }

    #[inline]
    /// Returns the point at infinity.
    pub fn infinity() -> Self {
        Self::Infinity(PhantomData)
    }

    #[inline]
    /// Returns true if the point is the point at infinity.
    pub fn is_infinity(&self) -> bool {
        matches!(self, Self::Infinity(_))
    }

    #[inline]
    pub fn is_in_prime_subgroup(&self) -> bool {
        (C::order() * self).is_infinity()
    }

    #[inline]
    pub fn clear_cofactor(&self) -> Self {
        C::cofactor() * self
    }
}

impl<F, C> Add for &Point<F, C>
where
    F: PrimeField + 'static,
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
    F: PrimeField + 'static,
    C: Curve<F>,
{
    type Output = Point<F, C>;

    fn mul(self, other: &Point<F, C>) -> Self::Output {
        if other.is_infinity() {
            Self::Output::infinity()
        } else {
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
}

impl<F, C> Neg for &Point<F, C>
where
    F: PrimeField + 'static,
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
