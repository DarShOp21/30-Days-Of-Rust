// Unit Tests
// Unit tests are designed to test small units of code, such as functions or methods, in isolation. In Rust, you typically write unit tests within the same file as the code they test. Here’s how to write a simple unit test:
#[cfg(test)]
mod tests{
    use adder::math;

    #[test]
    fn test_add(){
        assert_eq!(math::add(2, 3),5);
        assert_eq!(math::add(-1, 1),0);
        assert_eq!(math::add(0, 0),0);
    }
}

// Handling Failures
// By default, any test that panics fails. Let's force a failure to see how Rust handles it:
// #[test]
// fn if_fails(){
//     assert!(false);
// }

#[test]
#[should_panic]
fn it_panics() {
    assert_eq!("Hello", "world");
}

#[test]
#[should_panic(expected = "assertion `left == right` failed\n  left: \"Hello\"\n right: \"world\"")]
fn it_panics_with_message() {
    assert_eq!("Hello", "world");
}

fn main() {
    println!("Hello, world!");
}

// Create a Rust program that implements functions with unit tests and integration tests. Your program should:
//
// Implement a function that subtracts two numbers.
/// Subtracts two numbers.
///
/// # Examples
///
/// ```
/// let result = sub(5, 2);
/// assert_eq!(result, 3);
/// ```
fn sub(a : i32 , b : i32) -> i32{
    a-b
}
// Write unit tests for the subtraction function.
#[cfg(test)]
mod sub_test{
    use crate::sub;

    #[test]
    fn sub_tests(){
        assert_eq!(sub(5,3),2);
        assert_eq!(sub(10, 20),-10);
        assert_eq!(sub(0, 0),0);
        assert_eq!(sub(-10, -10),0);
    }
}
// Create an integration test in a separate file to test the subtraction function.
// Include a documentation test in the function’s comments.
