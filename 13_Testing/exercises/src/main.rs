// Exercise: Level 1
// Implement a function named multiply that multiplies two integers.

mod mul{
    pub fn multiply(a : i32 , b : i32) -> i32{
        a*b
    }
}

// Write unit tests for the multiply function to cover various cases.
#[cfg(test)]
mod tests{
    use crate::mul::{multiply};

    #[test]
    fn test_multiply(){
        assert_eq!(multiply(0,0),0);
        assert_eq!(multiply(10,20),200);
        assert_eq!(multiply(-5, 2),-10);
        assert_eq!(multiply(-1, -1),1);
    }
}

// Create an integration test in the tests directory to test the multiply function.
// Include a documentation test with examples in the function’s comments.


fn main() {
    println!("Hello, world!");
}
