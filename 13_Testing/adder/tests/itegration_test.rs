use adder::math::{sub,add};


#[cfg(test)]
mod tests{
    #[test]
    fn test_integration(){
        let result = super::add(2,3); // Import the function to test
        assert_eq!(result, 5);
    }

    #[test]
    fn integration_sub_test(){
        let res = super::sub(10, 20);
        assert_eq!(res,-10);
    }
}
