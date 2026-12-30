// Exercise: Level 1
// Create a module named shapes that contains a function circle_area to calculate the area of a circle given its radius.
mod shapes{
    pub fn circle_area(rad : f32) -> f32{
        std::f32::consts::PI*(rad.powi(2))
    }
}
// In the main function, call circle_area and print the result.
// Create a library crate named unit_converter with functions to convert units (e.g., meters to kilometers).


fn main() {
    let rad : f32 = 5.5;
    println!("The area of circle having radius {} is {}",rad,shapes::circle_area(rad));

    println!("{}",math_operations::trigonometry::sine(45.0));
}

// Exercise: Level 2
// Create a binary crate named temperature_converter that uses the unit_converter library crate to convert temperatures (Celsius to Fahrenheit).
// Create a module named statistics within your binary crate, containing functions to calculate mean and median of a list of numbers.
mod statistics{
    pub fn get_mean(numbers : Vec<f32>) -> f32{
        let count = numbers.len() as f32;
        let sum : f32 = numbers.iter().sum();
        sum/count
    }

    pub fn get_median(numbers : Vec<f32>) -> f32{
        let mut numbers = numbers;
        numbers.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mid = numbers.len() / 2;
        match numbers.len() % 2 {
            0 => (numbers[mid - 1] + numbers[mid]) / 2.0,
            _ => numbers[mid],
        }
    }
}
// Create a module named math_operations with functions for addition, subtraction, multiplication, and division.
// Implement a nested module trigonometry inside math_operations that includes functions for sine and cosine.
mod math_operations{
    pub fn add(a : i32 , b : i32) -> i32{
        a+b
    }

    pub fn sub(a: i32 ,b : i32) -> i32{
        a-b
    }

    pub fn mul(a : i32 , b : i32) -> i32{
        a*b
    }

    pub fn div(a : i32 , b : i32) -> f32{
        (a as f32/b as f32) as f32
    }

    pub mod trigonometry{
        use std::f32::consts::PI;

        fn deg_to_rad(deg: f32) -> f32 {
            deg * PI / 180.0
        }

        pub fn sine(deg : f32) -> f32 {
            let deg_in_rad = deg_to_rad(deg);

            deg_in_rad.sin()
        }

        pub fn cosine(deg : f32) -> f32 {
            let deg_in_rad = deg_to_rad(deg);

            deg_in_rad.cos()
        }
    }
}
