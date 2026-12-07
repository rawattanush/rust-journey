use lab12_trait_objects::*;

#[test]
fn q1_shapes() {
    assert_eq!(Square { side: 3.0 }.area(), 9.0);
    assert_eq!(Circle { r: 1.0 }.name(), "circle");
}

#[test]
fn q2_total_area() {
    let v: Vec<Box<dyn Shape>> = vec![Box::new(Square { side: 2.0 }), Box::new(Square { side: 1.0 })];
    assert_eq!(total_area(&v), 5.0);
}

#[test]
fn q3_largest_name() {
    let v: Vec<Box<dyn Shape>> = vec![Box::new(Square { side: 1.0 }), Box::new(Circle { r: 1.0 })];
    assert_eq!(largest_name(&v), Some("circle".to_string()));
    assert_eq!(largest_name(&[]), None);
}

#[test]
fn q4_pipeline() {
    let p = Pipeline::new().add_step(|x| x + 1).add_step(|x| x * 10);
    assert_eq!(p.run(2), 30);
    assert_eq!(Pipeline::new().run(7), 7);
}
