// Exercise: Level 1
// Define a struct for a rectangle and implement methods to calculate area and perimeter.
#[derive(Debug)]
struct Rectangle{
    width : u32,
    height : u32
}

impl Rectangle {
    fn calc_area(&self) -> u32{
        self.width*self.height
    }

    fn calc_perimeter(&self) -> u32{
        2*(self.height + self.width)
    }
}


fn main() {
   let rec1 : Rectangle = Rectangle { width: 23, height: 11 };

   println!("Area - {:?}",rec1.calc_area());
   println!("Perimeter - {:?}",rec1.calc_perimeter());
 
    // Create a program to demonstrate the use of struct update syntax.
   let rec2 : Rectangle = Rectangle { width: 21, ..rec1 };

   println!("Updated Rectangle : {:?}",rec2);

   let black = Color(0,0,0);
   println!("Black -> {:?}",black);

    let sq1 = Square{side : 11};
    let sq2 = Square{side : 10};
    let sq3 = Square{side : 10};

    println!("sq1 == sq2 -> {}",sq1.is_equal(&sq2));
    println!("sq2 == sq3 -> {}",sq2.is_equal(&sq3));

    let subject = get_instance();
    println!("{:?}",subject);
}

// Exercise: Level 2
// Write a program that uses a tuple struct to store RGB color values.
#[derive(Debug)]
struct Color(
    i32,i32,i32
);
// Implement a method on a struct that compares two struct instances for equality.
#[derive(Debug)]
struct Square{
    side : i32
}

impl Square {
    fn is_equal(&self, sq : &Square)->bool{
        return self.side == sq.side
    }
}

// Write a function that returns an instance of a unit-like struct.
#[derive(Debug)]
struct AlwaysEqual;

fn get_instance() -> AlwaysEqual {
    AlwaysEqual
}
