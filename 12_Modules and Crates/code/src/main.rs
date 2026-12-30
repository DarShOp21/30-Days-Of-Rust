use geometry::{self, Rectangle};

// Creating a Module and Using a Module
mod greetings{
    pub fn hello(){
        println!("Hello rustaceans");
    }
}

// Nested Modules
// You can create nested modules for better organization:
mod outer{
    pub mod inner{
        pub fn greet(){
            println!("Hello from inner module!!");
        }
    }

    pub fn greet(){
        println!("Hello from outer module!!");
    }
}


fn main() {
    greetings::hello();

    outer::greet();
    outer::inner::greet();

    println!("{}",math_operations::add(1,2));

    let rect = Rectangle::new(10.0, 4.5);
    println!("{:?}",rect.area());
}

// Hands-On Challenge
// Create a Rust program that demonstrates the use of modules and crates. Your program should:
//
// Create a module named math_operations that contains two public functions: add and subtract.
mod math_operations{
    pub fn add(a: i32 , b : i32) -> i32{
        a+b
    }

    pub fn sub(a : i32 , b : i32) -> i32{
        a-b
    }
}
// In the main function, call these functions and print their results.
// Create a new library crate named geometry with a function that calculates the area of a rectangle.
// Use your geometry crate in another binary crate to calculate and print the area.
