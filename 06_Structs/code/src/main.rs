#[derive(Debug)]
struct User{
    username : String,
    email : String,
    active : bool,
    sign_in_count : u64
}

fn create_User(username : String , email : String) -> User{
    User { username, email, active: true, sign_in_count: 1}
}


// Tuple Structs
// Tuple structs are similar to tuples, but they have a custom name and allow creating different types:
struct Color(i32,i32,i32);

// Unit-Like Structs
// A struct without any fields is called a unit-like struct:
struct AlwaysEqual;

// Structs with Methods
// You can implement methods on structs using impl:
#[derive(Debug)]
struct  Rectangle{
    width : u32,
    height : u32
}

impl Rectangle {
    fn area(&self)->u32{
        self.width*self.height
    }
}

fn main() {
    let user1 = User{
       username : "Darshan".to_string(),
       email : "darshanayare43@gmail.com".to_string(),
       active : true,
       sign_in_count : 1
    };

    println!("{:?}",user1);

    let user2 = create_User("Naresh".to_string(), "nareshay7982@gmail.com".to_string());

    println!("{:?}",user2);

    let user3 = User{
        email : "darshh@gmail.com".to_string(),
        ..user1
    };

    println!("{:?}",user3);

    let black = Color(0,0,0);

    println!("Color: {}, {}, {}", black.0, black.1, black.2);

    let _subject = AlwaysEqual;

    let rect = Rectangle{
        height : 10,
        width : 20
    };

    println!("The area of rectangle {:?} is {:?}",rect,rect.area());

    let book = Book{
        title : "Something I Never Told You".to_string(),
        author : "Bhinder Shravya".to_string(),
        pages : 253,
        publisher : "Penguin".to_string()
    };

    println!("{:?}",book);
    println!("Book name : {}",book.get_title());
    println!("No of pages : {}",book.get_page_count());
}


// Hands-On Challenge
// Create a program that defines and uses a struct for a book with fields like title, author, pages, and publisher.
#[derive(Debug)]
struct Book{
    title : String,
    author : String,
    pages : u32,
    publisher : String
}
// Write functions to calculate and display book details using the struct.
impl Book {
    fn get_title(&self)->String{
        self.title.to_string()
    }

    fn get_page_count(&self)->u32{
        self.pages
    }
}
