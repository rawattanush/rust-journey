use lab04_enums::*;

#[test]
fn q1_area() {
    assert!((Shape::Circle { r: 1.0 }.area() - std::f64::consts::PI).abs() < 1e-9);
    assert_eq!(Shape::Rect { w: 2.0, h: 3.0 }.area(), 6.0);
    assert!((Shape::Triangle { a: 3.0, b: 4.0, c: 5.0 }.area() - 6.0).abs() < 1e-9);
}

#[test]
fn q2_name() {
    assert_eq!(Shape::Rect { w: 1.0, h: 1.0 }.name(), "rect");
    assert_eq!(Shape::Circle { r: 1.0 }.name(), "circle");
}

#[test]
fn q3_parse_command() {
    assert_eq!(parse_command("push 5"), Some(Command::Push(5)));
    assert_eq!(parse_command("  PUSH -2 "), Some(Command::Push(-2)));
    assert_eq!(parse_command("pop"), Some(Command::Pop));
    assert_eq!(parse_command("push"), None);
    assert_eq!(parse_command("jump"), None);
}

#[test]
fn q4_describe() {
    assert_eq!(describe(None), "nothing");
    assert_eq!(describe(Some(0)), "zero");
    assert_eq!(describe(Some(-3)), "negative");
    assert_eq!(describe(Some(9)), "positive");
}

#[test]
fn q5_run() {
    use Command::*;
    assert_eq!(run(&[Push(1), Push(2), Add, Push(10)]), vec![3, 10]);
    assert_eq!(run(&[Push(1), Quit, Push(2)]), vec![1]);
    assert_eq!(run(&[Add, Pop]), Vec::<i64>::new());
}
