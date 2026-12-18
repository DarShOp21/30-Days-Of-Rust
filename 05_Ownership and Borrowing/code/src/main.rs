use std::io::Stdin;

fn print_string(s : &String){
    println!("{}",s);
}

fn modify_string(s : &mut String){
    s.push_str(", world");
}

fn takes_ownership(s : String){
    println!("{s}");
}

fn makes_copy(x : i32){
    println!("{}",x);
}

fn get_area(l : f32 , b : f32) -> f32{
    l*b
}

fn main() {
    // Moving Ownership
    // When a variable is assigned to another, the ownership is moved, not copied.
    let s1 : String = String::from("Darshan");
    let s2 : String = s1;    //the value of s1 is moved to s2
    println!("{}",s2);
    // println!("{} ",s1);  //this wont we valid

    // Borrowing and References
    // Borrowing allows you to pass references to values without taking ownership.
    
    let s : String = String::from("Hello");
    let s_copy : &String = &s;

    println!("s -> {}",s);
    println!("s_copy -> {}",s_copy);
    
    //Passing values by reference , here the function borrows the value and once done passes again
    //to the variable s
    print_string(&s);

    //Mutable References
    //You can borrow a mutable reference to allow modifying the data without taking ownership.
    let mut s3 : String = String::from("Hello");
    println!("{s3}");
    modify_string(&mut s3);
    println!("{s3}");

    // The Rules of Ownership
    // Each value has a single owner.
    // When the owner goes out of scope, the value is dropped.
    // You can have multiple immutable references, but only one mutable reference at a time.

    let s4 = String::from("Rust");
    takes_ownership(s4);
    let x = 5;
    makes_copy(x);  // x is still valid because integers are Copy
    println!("{x}");

    // Hands-On Challenge
    // Write a program that:
    //
    // Demonstrates moving and copying with variables.
    // String , Vec implements moving
    let s5 : String = String::from("Implementing moving..");
    let s6 : String = s5;
    println!("{s6}");
    // println!("{s5}");   //error will occur , bcoz the value s5 is moved to s6    
    // all the int values , float values and bool implements 
    let num1 : i32 = 6;
    let num2 = num1;
    println!("{num1} {num2}");  //no error will occur bcoz the i32 implements copy    
}
