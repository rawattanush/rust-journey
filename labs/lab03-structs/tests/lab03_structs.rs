use lab03_structs::*;

#[test]
fn q1_constructors() {
    assert_eq!(Rectangle::new(3, 4), Rectangle { width: 3, height: 4 });
    assert_eq!(Rectangle::square(5), Rectangle { width: 5, height: 5 });
}

#[test]
fn q2_area() {
    assert_eq!(Rectangle::new(3, 4).area(), 12);
}

#[test]
fn q3_can_hold() {
    let big = Rectangle::new(8, 7);
    assert!(big.can_hold(&Rectangle::new(5, 1)));
    assert!(!Rectangle::new(5, 1).can_hold(&big));
    assert!(!big.can_hold(&Rectangle::new(8, 1)));
}

#[test]
fn q4_scale() {
    let mut r = Rectangle::new(2, 3);
    r.scale(3);
    assert_eq!(r, Rectangle::new(6, 9));
}

#[test]
fn q5_counter() {
    let mut c = Counter::new();
    assert_eq!(c.increment(), 1);
    assert_eq!(c.increment(), 2);
    assert_eq!(c.get(), 2);
    c.reset();
    assert_eq!(c.get(), 0);
}
