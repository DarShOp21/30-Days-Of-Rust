use std::collections::{BTreeMap, HashMap, VecDeque};

fn main() {
    // Exercise: Level 1
    // Create a vector of integers, push values into it, and print the vector.
    let mut vec : Vec<i32> = vec![];
    vec.push(22);
    vec.push(12);
    println!("{:?}",vec);
    // Write a program to create a string and append characters to it, displaying the final string.
    let mut s = String::from("Hello");
    s.push_str(", World");
    println!("{:?}",s);
    // Implement a hash map to store names and ages of three people. Print each person's name and age.
    let mut  ages : HashMap<String, u32> = HashMap::new();
    ages.insert("Darshan".to_string(), 22);
    ages.insert("Siddhesh".to_string(), 21);

    for (key , val) in ages{
        println!("{:?} -> {:?}",key,val);
    }
    // Create a vector of strings, representing fruit names, and sort them in alphabetical order.
    let mut fruits : Vec<String> = vec![];
    fruits.push("Banana".to_string());
    fruits.push("Apple".to_string());
    fruits.push("Strawberry".to_string());

    println!("{:?}",fruits);

    fruits.sort();
    println!("{:?}",fruits);



    //Exercise: Level 2
    // Implement a program that tracks a list of tasks using a vector. Each task should have a description and a boolean indicating if it’s completed.
    let mut task : Vec<Task> = vec![];
    task.push(Task { desc: "complete the collections exercise".to_string(), completed: true });
    task.push(Task { desc: "read a book".to_string(), completed: false });
    println!("{:?}",task);
    task[1].completed = true;
    println!("{:?}",task);
    
    // Create a hash map to count the occurrences of words in a given sentence. Print each word with its count.
    let sent = "I am RUST developer";
    let mut word_count : HashMap<&str,usize> = HashMap::new();

    for word in sent.split_whitespace(){
        *word_count.entry(word).or_insert(0) += 1;
    }
    println!("{:?}",word_count);
    
    // Write a program using a BTreeMap
    // to store and print a sorted list of student names along with their scores.
    let mut stud_name : BTreeMap<&str,u32> = BTreeMap::new();
    stud_name.insert("Darshan", 80);
    stud_name.insert("Avani", 90);
    stud_name.insert("Sidd", 70);

    println!("{:?}",stud_name);
}

#[derive(Debug)]
struct Task{
    desc : String,
    completed : bool
}
