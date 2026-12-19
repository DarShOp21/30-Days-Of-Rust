enum Direction {
    East,
    West,
    North,
    South
}

// Using Enums with match
// The match statement is a powerful control flow construct that helps to match different enum variants.
enum TrafficLight{
    Red,
    Green,
    Yellow
}


// Methods on Enums
// Enums can also have methods defined on them, similar to structs.
enum Vehicle{
    Car(String),
    Bike(String)
}

impl Vehicle {
    fn drive(&self){
        match self {
            Vehicle::Car(name) => println!("Driving car : {}",name),
            Vehicle::Bike(name) => println!("Driving bike : {}",name)
        }
    }
}


fn action(light : &TrafficLight){
    match light{
        TrafficLight::Red => println!("Stop"),
        TrafficLight::Green => println!("Go"),
        TrafficLight::Yellow => println!("Slow down")
    }
}


// Enums with Data
// Enums can also hold data, which makes them very versatile.
#[derive(Debug)]
enum IpAddr {
    V4(String),
    V6(String),
}


fn main() {
    let move_direction : Direction = Direction::East;

    match move_direction {
        Direction::East => println!("Heading East!!"),
        Direction::West => println!("Heading West!!"),
        Direction::South => println!("Heading South!!"),
        Direction::North => println!("Heading North!!"),
    }

    let light = TrafficLight::Green;
    action(&light);

    let my_car = Vehicle::Car("Sedan".to_string());
    my_car.drive();


    let home = IpAddr::V4(String::from("127.0.0.1"));
    let loopback = IpAddr::V6(String::from("::1"));

    println!("Home address: {:?}", home);
    println!("Loopback address: {:?}", loopback);

    let payment_method : PaymentMethod = PaymentMethod::CreditCard("256486594120".to_string());

    payment_method.get_payment_method();
}

// Hands-On Challenge
// Create a Rust program that defines an enum representing a payment method: CreditCard, DebitCard, Cash, and PayPal. Write a function to print the payment method used.

enum PaymentMethod {
    CreditCard(String),
    DebitCard(String),
    Cash,
    PayPal
}

impl PaymentMethod{
    fn get_payment_method(&self){
        match self {
            Self::CreditCard(card_no) => println!("Using Credit Card of no - {}",card_no),
            Self::DebitCard(card_no) => println!("Using Debit Card of no - {}",card_no),
            Self::Cash => println!("Using cash"),
            Self::PayPal => println!("Using paypal")
        }
    }
}
