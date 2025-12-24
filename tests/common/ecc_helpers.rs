use {num_bigint::BigUint, num_traits::Num, rustcoin::ecc::*, std::sync::OnceLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestField;
impl PrimeField for TestField {
    fn prime() -> &'static BigUint {
        static P: OnceLock<BigUint> = OnceLock::new();
        P.get_or_init(|| BigUint::from_str_radix("31", 10).unwrap())
    }
}

pub type TestFieldElement = FieldElement<TestField>;

pub fn element(num: usize) -> TestFieldElement {
    TestFieldElement::new(BigUint::from(num))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCurve;

impl Curve<TestField> for TestCurve {
    fn a() -> &'static TestFieldElement {
        static A: OnceLock<TestFieldElement> = OnceLock::new();
        A.get_or_init(|| TestFieldElement::new(5_u8.into()))
    }

    fn b() -> &'static TestFieldElement {
        static B: OnceLock<TestFieldElement> = OnceLock::new();
        B.get_or_init(|| TestFieldElement::new(7u8.into()))
    }

    fn g() -> &'static TestPoint {
        static G: OnceLock<TestPoint> = OnceLock::new();
        G.get_or_init(|| {
            let x = BigUint::from_str_radix("5", 10).unwrap();
            let y = BigUint::from_str_radix("7", 10).unwrap();
            TestPoint::new(TestFieldElement::new(x), TestFieldElement::new(y)).unwrap()
        })
    }

    fn order() -> &'static BigUint {
        static ORDER: OnceLock<BigUint> = OnceLock::new();
        ORDER.get_or_init(|| BigUint::from_str_radix("36", 10).unwrap())
    }

    fn cofactor() -> &'static BigUint {
        static COFACTOR: OnceLock<BigUint> = OnceLock::new();
        COFACTOR.get_or_init(|| BigUint::from(4_u8))
    }
}

pub type TestPoint = Point<TestField, TestCurve>;

pub fn point(x: usize, y: usize) -> TestPoint {
    TestPoint::new(element(x), element(y)).unwrap()
}

pub fn infinity_point() -> TestPoint {
    TestPoint::infinity()
}

pub fn big_uint(num: &str, radix: u32) -> BigUint {
    BigUint::from_str_radix(num, radix).unwrap()
}
