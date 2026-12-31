use exercises::multiply;

#[cfg(test)]
#[test]
fn test_mul(){
    assert_eq!(multiply(0, 0),0);
    assert_eq!(multiply(10, -10),-100);
    assert_eq!(multiply(-10,-10),100);
}
