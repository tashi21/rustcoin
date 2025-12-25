mod common;

use common::ecc_helpers::*;

#[test]
fn test_element_ne() {
    let a = element(2);
    let b = element(2);
    let c = element(15);
    assert_eq!(a, b);
    assert!(a != c);
    assert!(!(a != b));
}

#[test]
fn test_element_add() {
    let a = element(2);
    let b = element(15);
    let c = element(17);
    assert_eq!(&a + &b, c);
    let a = element(21);
    let b = element(7);
    assert_eq!(&a + &c, b);
}

#[test]
fn test_element_sub() {
    let a = element(29);
    let b = element(4);
    let c = element(25);
    assert_eq!(&a - &b, c);
    let a = element(15);
    let b = element(30);
    let c = element(16);
    assert_eq!(&a - &b, c);
}

#[test]
fn test_element_mul() {
    let a = element(24);
    let b = element(19);
    let c = element(22);
    assert_eq!(&a * &b, c);
}

#[test]
fn test_element_pow() {
    let a = element(17);
    let b = element(15);
    assert_eq!(a.pow(3), b);
    let a = element(5);
    let b = element(18);
    let c = element(16);
    assert_eq!(&a.pow(5) * &b, c);
}

#[test]
fn test_element_div() {
    let a = element(3);
    let b = element(24);
    let c = element(4);
    assert_eq!(&a / &b, c);
    let a = element(17);
    let b = element(29);
    assert_eq!(a.pow(-3), b);
    let a = element(11);
    let b = element(13);
    assert_eq!(&c.pow(-4) * &a, b);
}

#[test]
fn test_point_ne() {
    let a = point(3, 7);
    let b = point(18, 77);
    assert!(a != b);
    assert!(!(a != a));
}

#[test]
fn test_point_add_one() {
    let a = infinity_point();
    let b = point(2, 5);
    let c = point(2, 26);
    assert_eq!(&a + &b, b);
    assert_eq!(&b + &a, b);
    assert_eq!(&b + &c, a);
}

#[test]
fn test_point_add_two() {
    let a = point(3, 7);
    let b = point(2, 5);
    let c = point(30, 1);
    assert_eq!(&a + &b, c);
}

#[test]
fn test_point_add_three() {
    let a = point(3, 7);
    let b = point(22, 16);
    assert_eq!(&a + &a, b);
}

#[test]
fn test_point_on_curve() {
    let a = TestPoint::new(element(1), element(4));
    assert!(a.is_err());

    let a = TestPoint::new(element(18), element(77));
    assert!(a.is_ok());
}
