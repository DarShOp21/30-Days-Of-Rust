fn greet(){
    println!("Helloo");
}


// Function Parameters
fn greet_user(name : &str){
    println!("Hello {name}");
}


// Return Values from Functions
fn add(a: i32 , b: i32) -> i32{
    a+b
}


// Nested Functions
fn outer_fn(){
    fn inner_fn(){
        println!("Log from inner function");
    }

    inner_fn();
}


// Functions with Multiple Return Values
fn calculate(a:i32 , b:i32) -> (i32,i32){
    (a+b,a*b)
}

// Function Recursion
fn factorial(num : i32)->i32{
    if(num == 0){
        1
    }else{
        num * factorial(num-1)
    }
}


// Hands-On Challenge
// Write a program that:

// Defines a function to check if a number is even or odd.
fn isEven(num : i32) -> bool{
    num%2==0
}

// Includes a function to calculate the area of a circle given its radius.
fn cal_area_of_circle(rad : f32)->f32{
    3.14*rad*rad
}

// Uses a recursive function to find the greatest common divisor (GCD) of two numbers.
fn gcd(num1 : u32 , num2 : u32) -> u32{
    if num2 == 0{
        return num1;
    } 

    return gcd(num2, num1%num2);
}

fn main() {
    greet();

    greet_user("darshan");

    let sum = add(2,3);
    println!("Sum of 2 and 3 is {sum}");

    outer_fn();

    let (sum,product) = calculate(2,3);
    println!("Sum is {} and Product is {}",sum,product);

    println!("Factorial of 7 is {}",factorial(7));

    println!("3 is even : {}",isEven(3));

    println!("Area of circle of radius 7.28 cm is {} cm^2",cal_area_of_circle(7.28));

    println!("GCD of 9 and 12 is {}\nGCD of 18 and 9 is {}",gcd(9,12),gcd(18,9));

}
