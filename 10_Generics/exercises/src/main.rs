use std::{fmt::Display, i32, io::Seek};

// Exercise: Level 1
// Write a generic function min_value<T> that returns the smaller of two values.
fn min_value<T : PartialOrd>(num1 : T , num2 : T) -> T{
    if num1 > num2{
        num1
    }else{
        num2
    }
}
// Create a generic struct Rectangle<T> and add a method area to calculate its area.
struct Rectangle<T>{
    len : T,
    bred : T
}

impl<T : std::ops::Mul<Output = T> + Copy> Rectangle<T> {
    fn area(&self) -> T{
        self.len * self.bred
    }
}

// Implement a generic function that takes a Vector of any type and prints each element.
fn print_elements<T : Display>(vec : Vec<T>){
    for element in vec{
        println!("{}",element);
    }
}

fn main() {

}

// Exercise: Level 2
// Write a generic function that swaps two variables of any type.
fn swap<T : Clone>(val1 : &mut T , val2 : &mut T){
    let mut temp : T = val1.clone();
    *val1 = val2.clone();
    *val2 = temp;
}

// Create an enum Result<T, E> similar to Rust's standard Result to handle success and error scenarios generically.
enum Result<T,E> {
    Ok(T),
    Err(E)
}

impl<T,E : std::fmt::Debug> Result<T,E>{
    fn is_ok(self)->bool{
        match self {
            Result::Ok(val) => true,
            Result::Err(err) => false
        }
    }

    fn unwrap(self)->T{
        match self {
            Result::Ok(val) => val,
            Result::Err(err) => panic!("called unwrap on Err : {:?}",err)
        }
    }
}

// Implement a trait Summary for a struct that provides a summary of the data it holds using generics.

