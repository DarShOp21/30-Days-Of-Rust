// Exercise: Level 1
// Define a trait Summarize with a method summarize that returns a string.
trait Summarize{
    fn summarize(&self)->String;
}

// Implement the Summarize trait for a Book struct. The summary should include the book’s title and author.
struct Book{
    name : String,
    author : String,
    pages : u32,
    price : u32
}

impl Summarize for Book {
    fn summarize(&self)->String {
        format!("The book '{}' is written by, {} having {} pages at {} rupees",self.name,self.author,self.pages,self.price)
    }
}

// Implement the Summarize trait for an Article struct. The summary should include the article's title and publication date.
struct Article{
    title : String,
    content  : String,
    author : String
}
impl Summarize for Article{
    fn summarize(&self)->String {
        format!("The article '{}' is written by {}",self.title , self.author)
    }
}

fn main() {
    // Create an instance of both Book and Article, and call the summarize method.
    let book = Book{
        name : "Was I Ever Enough".to_string(),
        author : "Yash Ranjit Jain".to_string(),
        pages : 235,
        price : 200
    };

    let article = Article{
        title : "LIFEEEE!!".to_string(),
        content : "GREATTTTTTTT".to_string(),
        author : "Darshan".to_string()
    };

    println!("{}",book.summarize());
    println!("{}",article.summarize());
    
    let sq = Square{side:12.4};
    print_area(&sq);
    println!("{:?}",sq);

    let dog = Dog::new();
    println!("{}",dog.speak());

    let cat = Cat::new();
    println!("{}",cat.speak());

    let vehicles : Vec<Box<dyn Move>> = vec![
       Box::new(Car{
           speed : 60.
       }),
       Box::new(Bicycle{
           speed : 20.
       }),
       Box::new(Airplane{
           speed : 300.
       })
    ];

    for vehicle in vehicles{
        println!("{}",vehicle.r#move());
    }
}

// Exercise: Level 2
// Implement a trait Area that calculates the area for different shapes (e.g., Rectangle and Circle).
trait Area {
    fn get_area(&self) -> f32;
}

#[derive(Debug)]
struct Square{
    side : f32
}
impl Area for Square {
    fn get_area(&self) -> f32 {
        self.side.powi(2)
    }
}
// Create a function that accepts a generic type constrained by the Area trait and prints the area of the shape.
fn print_area<T : Area>(shape : &T){
    println!("{}",shape.get_area());
}
// Define a struct Dog and a struct Cat. Implement a common Speak trait for both.
trait Speak {
    fn new() -> Self;

    fn speak(&self)->String;
}

struct Dog;

impl Speak for Dog {
    fn new() -> Self {
        Dog
    }

    fn speak(&self)->String {
        format!("Whof Whof!!")
    }
}

struct Cat;

impl Speak for Cat {
    fn new() -> Self {
        Self
    }

    fn speak(&self)->String {
        format!("Meow Meow!!")
    }
}

// Create a trait Move with a method move and implement it for different types. Create a vector of trait objects and iterate over them to demonstrate dynamic dispatch.
trait  Move {
    fn r#move(&self) -> String;
}

struct Car{
    speed : f32
}

struct Bicycle {
    speed: f32,
}

struct Airplane {
    speed: f32,
}

impl Move for Car {
    fn r#move(&self) -> String {
        format!("Car moving at {:.1} km/h", self.speed)
    }
}

impl Move for Bicycle {
    fn r#move(&self) -> String {
        format!("Bicycle moving at {:.1} km/h", self.speed)
    }
}

impl Move for Airplane {
    fn r#move(&self) -> String {
        format!("Airplane flying at {:.1} km/h", self.speed)
    }
}

