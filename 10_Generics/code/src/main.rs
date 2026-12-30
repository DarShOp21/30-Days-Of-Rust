// Creating Generic Functions
// Generics make functions more flexible by enabling them to work with different types. Let’s look at an example of a generic function:
//
// Generic functions allow you to create more flexible and reusable code by defining functions that can work with any data type. You specify a placeholder for the type, and the compiler figures out the specific types at compile time.

fn largest<T : PartialOrd>(list: &[T]) -> &T{
    let mut largest = &list[0];
    for item in list.iter(){
        if item > largest{
            largest = item;
        }
    }
    largest
}


// Structs with Generics
// Structs can also benefit from generics, allowing you to create data structures that work with different types. Here’s an example of a generic struct:

#[derive(Debug)]
struct Point<T>{
    x : T,
    y : T
}


// Enums with Generics
// Enums can also be made generic to handle different types. This is particularly useful when representing optional values or result types:

#[derive(Debug)]
enum Option<T> {
    Some(T),
    None
}


// Generics with Traits
// Generics can be constrained by traits to ensure they implement specific behavior. For instance, you can use Display to ensure a type can be printed:

fn print_item<T : std::fmt::Display>(value : T){
    println!("{}",value);
}

// Type Constraints and Bounds
// When defining generics, you can specify constraints using trait bounds to ensure that the generic type meets certain criteria. For example, a generic function can require that the type implements the Clone trait:

fn clone_item<T : Clone>(item : T) -> T{
    item.clone()
}


// Lifetimes with Generics
// Lifetimes can be specified with generics to ensure that references are valid for as long as needed. For example:

fn longest<'a>(s1: &'a str , s2: &'a str) -> &'a str{
    if s1.len() > s2.len() {
        s1
    } else {
        s2
    }
}

fn main() {
    let numbers = vec![1,2,8,6,9,4];
    println!("{:?}",largest(&numbers));

    let chars = vec!['b','e','a','m','t'];
    println!("{:?}",largest(&chars));

    let int_point = Point{ x : 1, y : 8};
    let float_point = Point{x : 2.5 , y : 9.8};

    println!("{:?}",int_point);
    println!("{:?}",float_point);


    let number = Option::Some(5);
    let text = Option::Some("Generics in Rust");
    let no_value : Option<i32> = Option::None;

    println!("{:?}",number);
    println!("{:?}",text);
    println!("{:?}",no_value);

    print_item(2);
    print_item("Hiiii");


    let copy = clone_item(10);
    println!("{}",copy);

    println!("{:?}",longest("hii", "hello"));

    let pair = Pair{first : "Rust", second : 11};
    pair.show();
}

// Hands-On Challenge
// Create a Rust program that uses generics to perform the following:
//
// Write a generic function that can accept two values and return the larger of the two.
fn larger<T : PartialOrd>(val1 : T , val2 : T) -> T{
    if val1 > val2{
        val1
    }else{
        val2
    }
}

// Create a struct with two generic types and implement a method to display both.
#[derive(Debug)]
struct Pair<U,V>{
    first : U,
    second : V
}

impl<U: std::fmt::Debug,V: std::fmt::Debug> Pair<U,V> {
   fn show(&self){
       println!("Pair contains : {:?}, {:?}",self.first , self.second);
   } 
}
// Define an enum that uses generics to store either a number or text.
enum NT<T,E>{
    Number(T),
    Text(E)
}
