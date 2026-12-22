use std::collections::{BTreeMap, HashMap, LinkedList, VecDeque};

fn main() {
//     Vectors
//     Vectors are resizable arrays that can hold multiple values of the same type. You can push or pop values dynamically.

    let mut vec : Vec<i32> = Vec::new();

    vec.push(2);
    vec.push(7);
    vec.push(10);
    println!("{:?}",vec);

    vec.pop();
    vec.pop();
    println!("{:?}",vec);

// Strings
// Strings in Rust are collections of characters. The String type is mutable, while &str is an immutable string slice.

    let mut str : String = String::from("Hello");
    println!("{str}");
    str.push_str(", world");
    println!("{str}");

// Hash Maps
// Hash maps store key-value pairs and provide efficient access to data.
    let mut scores = HashMap::new();
    scores.insert("Alice", 10);
    scores.insert("Bob", 9);
    
    println!("{:?}",scores);

    let bob_score = scores.get("Bob").unwrap();
    println!("Bob's score - {bob_score}");

// BTreeMap
// BTreeMap is an ordered map implementation that stores key-value pairs in a sorted manner. It is useful when you need to maintain order and perform range queries.

    let mut sorted_scores = BTreeMap::new();

    sorted_scores.insert("Darshan", 8);
    sorted_scores.insert("Karan", 7);
    sorted_scores.insert("Aarya", 9);

    println!("{:?}",sorted_scores);

// VecDeque
// VecDeque is a double-ended queue that allows efficient addition and removal of elements from both ends. This is beneficial when you need a queue-like structure but also require quick access to both the front and back.
    
    let mut queue : VecDeque<i32> = VecDeque::new();

    queue.push_back(1);
    queue.push_back(2);
    queue.push_front(3);
    
    println!("{:?}",queue);

// LinkedList
// LinkedList is a doubly linked list, which allows for efficient insertions and deletions from both ends. It is useful when you need a collection that frequently changes size and requires efficient element removal.

    let mut list : LinkedList<i32> = LinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_front(3);
    println!("{:?}",list);




// Hands-On Challenge
// Create a Rust program that manages a simple inventory system using collections. Implement the following functionalities:
//
// Store items in a vector.
    let mut items : Vec<String> = vec![];
    items.push("Apple".to_string());
    items.push("Banana".to_string());
    items.push("Strawberry".to_string());
    println!("{:?}",items);
// Use a hash map to track the quantities of each item.
    let mut quantities : HashMap<String,u32> = HashMap::new();
    quantities.insert("Apple".to_string(), 12);
    quantities.insert("Banana".to_string(), 6);
    quantities.insert("Strawberry".to_string(), 10);
    println!("{:?}",quantities);
    // Allow adding, removing, and updating item quantities.
    *quantities.get_mut("Apple").unwrap() += 5;
    quantities.retain(|item, _| item!="Banana");
    println!("{:?}",quantities); 
}
