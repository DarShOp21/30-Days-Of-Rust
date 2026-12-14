use chrono::{Local};

fn main() {
// Declare and print a variable holding your name.
// Create a mutable integer variable representing your current age and update it by adding one.
// Use a floating-point variable to store your favorite number and print it.
// Include a boolean variable that indicates whether you are learning Rust (set it to true).
// Use a character variable to store the first letter of your name.

    let name = "Darshan Ayare";
    let mut age = 21;
    age+=1;
    let fav_no = 21.04;
    let learning_rust = true;
    let initail = 'D';

    println!("Name : {}",name);
    println!("Updated age : {}",age);
    println!("Favorite Number : {}",fav_no);
    println!("Learning Rust : {}",learning_rust);
    println!("Initial : {}",initail);

// Exercise: Level 1
// Declare a variable named my_age and set it to your age.
// Print the value of my_age to the console.
// Create a mutable variable named my_height and assign it your height in centimeters. Update it to a new height.
// Declare a variable my_name and assign it your name as a string. Print it to the console.
// Create a variable is_student and set it to true if you are a student, or false otherwise. Print the value.
// Create a variable birth_year and calculate your birth year by subtracting your age from the current year (you can use a hardcoded current year, e.g., 2024). Print the value.

    let my_age = 22;
    println!("Age : {}",my_age);
    let mut my_height = 158.22;
    my_height = 159.11;
    let my_name = "Darshan Ayare";
    println!("Name : {}",my_name);
    let is_student = false;
    println!("Is student : {}",is_student);

    let curr = 2026;
    let birth_year = curr - my_age; 
    println!("{}",birth_year);

// Exercise: Level 2
// Create variables for each numeric type (integer and float) and print their values:
// An integer variable my_integer set to any integer value.
// A floating-point variable my_float set to any float value.
// Declare a boolean variable is_learning_rust and set it to true. Print the value.
// Create a character variable favorite_letter and assign it your favorite letter. Print it.
// Create an array of integers called my_scores that holds your last five test scores. Print the entire array.
// Create a string variable hobby and assign it one of your hobbies. Print it, and then concatenate it with another string to create a sentence (e.g., "I enjoy [hobby]!"). Print the complete sentence.

    let my_integer = 21;
    println!("{}",my_integer);
    let my_float = 21.21;
    println!("{}",my_float);
    let is_learning_rust = true;
    println!("{}",is_learning_rust);
    let favorite_letter = "S";
    println!("{}",favorite_letter);
    let my_scores : [i32;5] = [8,9,8,7,10];
    println!("{:?}",my_scores);
    let hoppy = "gaming";
    println!("{}",hoppy);
} 
