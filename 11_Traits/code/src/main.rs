// Defining Traits
// Traits are defined using the trait keyword. They act as interfaces for structs, specifying a set of methods that must be implemented.

trait Greet {
    fn greet(&self) -> String;
}

trait Describe{
    fn description(&self) -> String;
}

struct Person{
    name : String,
    age : u32
}

impl Greet for Person {
    fn greet(&self) -> String {
       format!("Hello, my name is {}",self.name) 
    }
}

impl Describe for Person{
    fn description(&self) -> String{
        format!("{} is {} years old",self.name , self.age)
    }
}



// Common Traits in Rust
// Rust provides several common traits that can be implemented, including:
//
// Clone: Allows for creating a copy of a value.
// Debug: Enables formatting a value for debugging.
// PartialEq: Allows for comparing two values for equality.
// Iterator: Provides functionality for iterating over collections.

#[derive(Debug,Clone)]
struct Item{
    name : String,
    value : i32
}



// Traits with Generics
// Traits are often used with generics to make code more flexible:
#[derive(Debug)]
struct Container<T>{
    value : T
}

impl<T> Container<T>{
    fn new(value : T) -> Self {
        Container{
            value 
        }
    }
}

fn main() {
    let person = Person{
        name : "Darshan".to_string(),
        age : 22
    };

    println!("{:?}",person.description());

    let item = Item{
        name : "Pen".to_string(),
        value : 10
    };

    let item_clone = item.clone();

    println!("Item : {:?} , Cloned : {:?}",item , item_clone);

    let container = Container::new("SOMETHING");
    println!("{:?}",container);

    println!("\n\nHands-On Challenge");

    let my_car = Car { brand: "Toyota".to_string() };
    let my_bike = Bike { brand: "Trek".to_string() };

    print_description(&my_car);
    print_description(&my_bike);

}

// Hands-On Challenge
// Create a Rust program that:
//
// Defines a trait named Describe with a method describe that returns a string.
trait Describe2{
    fn describe(&self) -> String;
}
    
// Implements the trait for two different structs: Car and Bike.
struct Car{
    brand : String
}

struct Bike{
    brand : String
}

impl Describe2 for Car{
    fn describe(&self) -> String{
        format!("This is a car from {}",self.brand)
    }
}

impl Describe2 for Bike{
    fn describe(&self) -> String{
        format!("This is a bike from {}",self.brand)
    }
}

// Uses a generic function to print the description of any item that implements Describe.
fn print_description<T: Describe2>(item: &T) {
    println!("{}", item.describe());
}
