// Exercise: Level 1
// Write a function that takes a string, borrows it, and returns its length.
fn get_len(s : &String) -> usize {
    s.len()
}

// Implement a function that accepts a mutable reference and modifies the data.
fn modigy_str(s : &mut String){
    s.push_str(" - modified");
}


// Exercise: Level 2
// Write a program that uses mutable references to swap two variables.
fn swap_no(a : &mut i32,b : &mut i32){
    *a = *a+*b;
    *b = *a-*b;
    *a = *a-*b;
}
// Implement a function to clone a vector without transferring ownership.
fn create_clone<T : Clone>(vec : &Vec<T>) -> Vec<T>{
    vec.clone()
}

// Create a recursive function to find the factorial of a number using borrowed values.
fn get_factorial(num : &u32) -> u32{
    if *num == 0 || *num == 1{
        1
    }else{
        (*num)*(get_factorial(&(num-1))) 
    }
}

// Write a function that counts the occurrences of a character in a string without taking ownership.
fn get_count(s : &str , b : char)->u32{
    s.matches(b).count() as u32 
}

fn main() {
    let mut s : String = String::from("Darshan");

    println!("{}",get_len(&s));

    modigy_str(&mut s);
    println!("{}",s);

    let mut a : i32 = 10;
    let mut b : i32 = 20;
    println!("PRE SWAP :: a -> {} , b -> {}",a,b);
    swap_no(&mut a, &mut b);
    println!("POST SWAP :: a -> {} , b -> {}",a,b);

    let vec : Vec<i32> = vec![1,2,3];
    let clone = create_clone(&vec);

    println!("{:?}",vec);
    println!("{:?}",clone);

    let num : u32 = 5;
    println!("The factorial of 5 is {}",get_factorial(&num));

    println!("Occurence of 'a' in {} is {}",s,get_count(&s, 'a'));
}
