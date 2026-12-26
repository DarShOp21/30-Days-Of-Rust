use core::fmt;
use std::{fs::{self, File}, i32, io::{self, Read, Write}};

fn main() {
    //    Panic
    //Panic is a mechanism Rust uses to handle unrecoverable errors. When a panic occurs, the program stops executing, and an error message is printed to the console. Panics are generally avoided in production code as they indicate critical failures.

    let v : Vec<i32> = vec![1,2,3];

    // println!("{:?}",v[99]); //This will panic


//     Abort & Unwind
// When a panic occurs, Rust allows two different behaviors:
//
// Unwinding: The stack is unwound, and destructors for all in-scope variables are called. This is the default.
// Aborting: The process terminates immediately without unwinding. This can be more efficient but doesn’t clean up. You can enable this behavior with panic = "abort" in your Cargo.toml:


//     Option & Unwrap
// The Option type is used for values that can be either present or absent. It has two variants:
//
// Some(T) for a value of type T.
// None to indicate the absence of a value.
// Rust provides methods like .unwrap() to quickly extract the value from an Option, but it will panic if the Option is None. Use .unwrap_or() or .unwrap_or_else() for safer alternatives.

    fn get_values(index : usize) -> Option<i32> {
        let values = vec![10,20,30];

        values.get(index).copied()
    }

    let value = get_values(5).unwrap_or(-1);
    println!("{:?}",value);


//     Result Type
// The Result type allows you to handle recoverable errors. It is an enum with two variants:
//
// Ok(T) for successful outcomes.
// Err(E) for errors.
// The ? operator simplifies error handling by propagating errors automatically.

    fn read_file(file_name : &str) -> Result<String, io::Error>{
        let mut file = File::open(file_name)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;
        Ok(contents)
    }
   
    match read_file("hello.txt") {
        Ok(content) => println!("File content : {:?}",content),
        Err(e) => eprintln!("Error reading file : {:?}",e)
    }

//     Handling Multiple Error Types
// When a function might return different types of errors, Rust allows you to create unified error handling using the Box<dyn Error> trait or a custom enum.

    #[derive(Debug)]
    enum MyError{
        Io(io::Error),
        Parse(std::num::ParseIntError)
    }

    impl fmt::Display for MyError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                MyError::Io(e) => write!(f, "I/O error: {}",e),
                MyError::Parse(e) => write!(f, "Parse error: {}",e)
            }
        }
    }

    fn read_file2(filename: &str) -> Result<String,MyError>{
        let mut file = File::open(filename).map_err(MyError::Io)?;
        let mut contents = String::new();
        file.read_to_string(&mut contents).map_err(MyError::Io)?;
        Ok(contents)
    }

    println!("{:?}",read_file2("hell.txt"));

//     Iterating Over Results
// Rust allows you to work with collections of Results by using methods like .collect(). This enables you to handle multiple possible errors efficiently.

    fn parse_numbers(input: Vec<&str>) -> Vec<Result<i32, std::num::ParseIntError>> {
        input.iter().map(|s| s.parse::<i32>()).collect()
    }

    let inputs = vec!["42", "93", "hello"];
    let results: Vec<_> = parse_numbers(inputs);

    for result in results {
        match result {
            Ok(num) => println!("Parsed number: {}", num),
            Err(e) => eprintln!("Error parsing input: {}", e),
        }
    }

    hands_on_challenge();

}


fn hands_on_challenge(){
// Hands-On Challenge
// Now it’s time for you to apply what you've learned! Create a Rust program that demonstrates error handling in various scenarios. Implement the following functionalities:
//
// Write a function that reads a file and returns its contents or an error if it fails.
fn read_file(file_path : &str) -> Result<String,io::Error>{
    let mut file = File::open(file_path)?;
    let mut content = String::new();

    file.read_to_string(&mut content)?;

    Ok(content)
}

println!("{:?}",read_file("hello2.txt"));

// Implement a function that processes user input and returns a custom error for invalid input.
fn process_input() -> Result<f32,Box<dyn std::error::Error>>{
    println!("Enter a anything : ");
    std::io::stdout().flush()?;
    let mut input = String::new();
    std::io::stdin().read_line(&mut input)?;

    Ok(input.trim().parse::<f32>()?) 
}

println!("{:?}",process_input());

// Use Option to return values from a function that might not always have a result.
fn get_val()->Option<i32>{
    let rand : i32 = rand::random_range(1..=10);

    if rand > 8{
        return Some(rand);
    }

    None
}

println!("{:?}",get_val());
}
