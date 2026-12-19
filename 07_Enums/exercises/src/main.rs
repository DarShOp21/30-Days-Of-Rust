// Exercise: Level 1
// Create an enum called Weather with variants: Sunny, Rainy, Cloudy, and Windy.
// Use a match statement to print out a message for each weather condition.

use core::f64;
use std::{io::Write, str::FromStr};


enum  Weather {
    Sunny,
    Rainy,
    Cloudy,
    Windy
}

impl Weather {
    fn get_condition(&self){
        match self {
            Self::Sunny => println!("Its sunny weather"),
            Self::Rainy => println!("Its rainy weather"),
            Self::Windy => println!("Its windy weather"),
            Self::Cloudy => println!("Its cloudy weather")
        }
    }
}


// Define an enum Device that can hold values Laptop, Tablet, and Phone, each containing a string (e.g., model name). Write a method to display the device information.
enum Device {
    Laptop(String),
    Tablet(String),
    Phone(String)
}

impl Device {
    fn get_info(&self){
        match self {
            Self::Phone(model) => println!("Phone - {}",model),
            Self::Laptop(model) => println!("Laptop - {}",model),
            Self::Tablet(model) => println!("Tablet - {}",model)
        }
    }
}

// Create an enum called TrafficLight with variants Red, Yellow, and Green.
// Implement a function get_light_duration that returns the duration for each light:
// Red: 30 seconds
// Yellow: 5 seconds
// Green: 20 seconds
// Use a match statement to print the duration of each traffic light.
#[derive(Debug)]
enum TrafficLight {
    Red,
    Yellow,
    Green
}

impl TrafficLight {
    fn get_light_duration(&self) -> u32{
        match self {
            Self::Red => 30,
            Self::Green => 20,
            Self::Yellow => 5
        }
    }
}

fn main() {
   let weather : Weather = Weather::Rainy;

   weather.get_condition();


   let device : Device = Device::Laptop("Lenovo".to_string());
   device.get_info();

   let traffic_light : TrafficLight = TrafficLight::Yellow;

    println!("Traffic light - {:?} has duration {} seconds",traffic_light,traffic_light.get_light_duration());

   let file = FileFormat::PDF(200.0); 
   file.get_info();

   let status = Status::Suspended;
   status.handle_enum();

   let order_status = set_status();
   println!("{:?}",order_status);

   let shape : Shape = Shape::Triangle(3.0,9.0,7.7);
    println!("{:?}",shape.calculate_area());
}

// Exercise: Level 2
// Write an enum FileFormat with variants PDF, Word, and Excel, each variant containing a file size (integer). Define a method on the enum to print the file format and size.
#[derive(Debug)]
enum FileFormat {
    PDF(f32),
    Word(f32),
    Excel(f32)
}

impl FileFormat {
    fn get_info(&self){
        match self {
            Self::PDF(size) => println!("PDF - {} KB",size),
            Self::Word(size) => println!("Word - {} KB",size),
            Self::Excel(size) => println!("Excel - {} KB",size)
        }
    }
}

// Create an enum Status with variants: Active, Inactive, and Suspended. Use the if let control flow to handle the enum.
#[derive(PartialEq)]
enum Status {
    Active,
    Inactive,
    Suspended
}

impl Status {
    fn handle_enum(&self){
        if *self == Status::Active {
            println!("Status Active");    
        }else if *self == Status::Inactive{
            println!("Status Inactive");
        }else{
            println!("Status Suspended");
        }
    }
}

// Define a program that mimics an online order with enum OrderStatus containing Pending, Shipped, and Delivered. Write a function that takes OrderStatus as input and prints out the current order status.

fn get_input<T : FromStr>(prompt : &str)->T{
    println!("{}",prompt);
    std::io::stdout().flush().expect("Unable to flsuh");

    let mut value = String::new();

    std::io::stdin().read_line(&mut value)
        .expect("Failed to read line");

    value
        .trim()
        .parse()
        .unwrap_or_else(|_| panic!("Failed to parse input"))
}

#[derive(Debug)]
enum OrderStatus {
    Pending,
    Shipped,
    Delivered
}

fn set_status() -> Option<OrderStatus>{
    println!("Select the no. for the status : ");
    let val : i32 = get_input("1. Pending    2. Shipped     3. Delivered");
    
    match val {
        1 => Some(OrderStatus::Pending),
        2 => Some(OrderStatus::Shipped),
        3 => Some(OrderStatus::Delivered),
        _ => {
            println!("Invalid Input");
            None
        } 
    }
}



// Create an enum called Shape with variants Circle(f64) for the radius, Rectangle(f64, f64) for width and height, and Triangle(f64, f64, f64) for the lengths of the three sides.
enum Shape {
    Circle(f64),
    Rectangle(f64,f64),
    Triangle(f64,f64,f64)
}

// Implement a function calculate_area that takes a Shape and returns the area of the shape:
// For a circle, use the formula πr².
// For a rectangle, use width * height.
// For a triangle, use Heron's formula.
impl Shape {
    fn calculate_area(&self)->f64{
        match self {
            Self::Triangle(a,b,c) => {
                let semi_perimeter : f64 = (a+b+c)/2 as f64;
                (semi_perimeter*(semi_perimeter-a) * (semi_perimeter-b) * (semi_perimeter-c)).sqrt()
            },
            Self::Circle(r) => f64::consts::PI*r*r,
            Self::Rectangle(w,h) => w*h 
        }
    }
}
// Test your function with different shapes and print the areas.
