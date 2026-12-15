use std::{io::{self, Write}, str::FromStr};

fn read_input<T: FromStr>(prompt: &str) -> T {
    print!("{}",prompt);
    io::stdout().flush().expect("Unable to flush");

    let mut value = String::new(); 
    io::stdin().read_line(&mut value)
        .expect("Failed to read line");

    value
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("Failed to parse input") )
}


fn main() {

// Exercise: Level 1
// Write a program that checks if a number is even or odd using the if statement.
    let num : i32 = read_input("Enter a number");

    if num%2 == 0{
        println!("{} is even number",num);
    }else{
        println!("{} is odd number",num);
    }

    println!("\nwhile loop that prints numbers from 1 to 10.");
// Create a while loop that prints numbers from 1 to 10.
    let mut num : i32 = 1;
    while num <= 10 {
        println!("{}",num);
        num+=1;
    }

// Use the for loop to iterate over an array of your favorite colors and print each one.
    println!("\nfor loop to iterate over an array of your favorite colors and print each one.");
    let arr: [&str;3] = ["black","yellow","blue"];

    for val in arr{
        println!("{}",val);
    } 

// Create a simple calculator using the match statement that performs addition, subtraction, multiplication, or division based on user input.
    let num1 : f32 = read_input("Enter 1st number: ");
    let num2 : f32 = read_input("Enter 2nd number: ");
    
    println!("Select the calculation Option for {} and {}",num1,num2);
    println!("1. Addition \n2. Subtraction \n3. Multiplication \n4. Division");
    let operation : i32 = read_input("Enter the operation number i.e. 1 or 2 or 3 or 4: \n");

    match operation{
        1 => println!("{}",num1+num2),
        2 => println!("{}",num1-num2),
        3 => println!("{}",num1*num2),
        4 => println!("{}",num1/num2),
        _ => println!("Invalid input")
    }
    
// Write a program that continuously takes user input until the word "exit" is typed, using a loop.
    loop{
        let mut input = String::new();
        println!("Enter an input");

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to take input");

        let input = input.trim();
            
        match input{
            "exit" => break,
            _ => println!("You entered {}",input)
        }
    }

}
