use std::{io::{self, Write}, str::FromStr};

fn read_input<T: FromStr>(prompt: &str) -> T {
    println!("{}",prompt);
    io::stdout().flush().expect("Unable to flush");

    let mut value = String::new();

    io::stdin().read_line(&mut value)
        .expect("Failed to read line");

    value
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("Failed to parse input"))
}


// Exercise: Level 1
// Write a function that takes a string and returns its length.
fn str_len(s : &str)->usize{
    s.len()
}
// Create a function that returns the maximum of two numbers.
fn get_max(num1 : f64 , num2 : f64) -> f64{
    if num1 > num2 {num1}else{num2}
}
// Define a function to convert Celsius temperatures to Fahrenheit.
fn celsius_to_fahrenheit(num : f64)->f64{
    num*1.8+32.0
}
// Write a function to print the multiplication table of a given number.
fn print_table(num : u64){
    for i in 1..11{
        let mul : u64 = i*num;
        println!("{:?} * {:?} = {:?}",num , i , mul);
    }
}
// Implement a function that takes two integers and returns their greatest common divisor (GCD).
fn gcd(num1: u32 , num2:u32)->u32{
    if num2 == 0 {
        num1
    }else{
        gcd(num2 , num1%num2)
    }
}


fn main() {
    println!("Size of 'hello darshan' is {}",str_len("hello darshan"));

    println!("The max btwn 5 and 9 is {}",get_max(5.0, 9.0));

    println!("18.8 deg. celsius in Fahrenheit is {}",celsius_to_fahrenheit(18.8));

    println!("The table of 9 is :");
    print_table(9);
    println!("GCD of 9 and 12 is {}\nGCD of 18 and 9 is {}",gcd(9,12),gcd(18,9));


    println!("The 5rd fibb is {}",fibb(5));

    let mut  vec : Vec<i32> = [8,3,1,90].to_vec();

    println!("The avg of {:?} is {}",vec,get_avg(&vec));

    println!("The number of vowels in 'Darshan Ayare' is {}",count_vowels("Darshan Ayare"));
    calculator_simulator();

    println!("Vector before sorting : {:?}",vec);
    bubble_sort(&mut vec);
    println!("Vector after sorting : {:?}",vec);

    let rad : f32 = 8.76;

    println!("Radius of circle - {}\nArea of circle - {}\nCircumference of circle - {}",rad,get_measure(rad).0,get_measure(rad).1);
}


// Exercise: Level 2
// Write a recursive function to find the nth Fibonacci number.
fn fibb(num : u32)->u32{
    if num == 0 || num == 1{
        1
    }else{
        fibb(num-1)+fibb(num-2)
    }    
}

// Create a function that takes a list of numbers and returns the average.
fn get_avg(list : &Vec<i32>)->f32{
    let mut sum : f32 = 0.0;

    for val in list{
        sum += *val as f32;
    }

    sum/list.len() as f32
}
// Implement a function that accepts a string and returns the number of vowels in it.
fn count_vowels(s : &str) -> usize{
    s.chars()
        .filter(|c| "aeiouAEIOU".contains(*c))
        .count()
}
// Write a program that simulates a calculator with functions for addition, subtraction, multiplication, and division.

fn calculator_simulator(){
    println!("Enter the operation to perform: ");
    loop {
        println!("1. addition   2. subtraction  3. multiplication   4. division 5. exit");
        let option : u8 = read_input("Enter the option");
        
        match option {
            1 => {
                let num1 : f32 = read_input("Enter the first number");
                let num2 : f32 = read_input("Enter the second number");

                println!("The sum of {} and {} is {}",num1,num2,num1+num2);
            },
            2 => {
                let num1 : f32 = read_input("Enter the first number");
                let num2 : f32 = read_input("Enter the second number");

                println!("The subtraction of {} from {} is {}",num2 , num1 , num1-num2);
            },
            3 => {
                let num1 : f32 = read_input("Enter the first number");
                let num2 : f32 = read_input("Enter the second number");

                println!("The multiplication of {} and {} is {}",num1, num2 , num1*num2);
            },
            4 => {
                let num1 : f32 = read_input("Enter the first number");
                let num2 : f32 = read_input("Enter the second number");
                
                println!("The division of {} by {} is {:.2}",num1,num2,(num1/num2));
            },
            5 => break,
            _ => println!("Invalid input")
        }
    }
}

// Implement a function to sort an array of integers using the bubble sort algorithm.
fn bubble_sort(vec : &mut Vec<i32>){
    let size = vec.len();

    for i in 0..size{
        let mut swapped : bool = false;
        
        for j in 0..size-i-1{
            if vec[j] > vec[j+1]{
                vec.swap(j, j+1);
                swapped = true;
            }
        } 

        if !swapped{
            break;
        }
    } 
}

// Write a function that uses nested functions to calculate the area and circumference of a circle.
fn get_measure(rad : f32) -> (f32,f32){
    let get_area = |rad : f32| rad*rad*std::f32::consts::PI;

    let get_circumference = |rad: f32| 2.0*rad*std::f32::consts::PI;

    (get_area(rad),get_circumference(rad))
}
