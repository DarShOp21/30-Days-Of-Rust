// Understanding Macros
// Macros are a way to write code that writes other code (often called "metaprogramming"). They allow you to reduce boilerplate, create custom syntaxes, and generate repetitive code on-the-fly. Unlike functions, macros are expanded at compile-time, meaning they run before your code is compiled.
// In Rust, macros can be a bit more complex than in other languages, but they provide exceptional power and flexibility. Macros expand at compile time, which means they can manipulate the code itself before it is compiled.

//  Macro Basics
// Macros in Rust aren't functions. While functions are evaluated at runtime, macros work at compile-time. This gives them unique powers, such as the ability to generate code and avoid duplication.
// Key differences between functions and macros:
//
// Functions take values as input; macros take code as input.
// Macros can work on syntax; functions cannot.
// Macros are expanded during the compilation phase, while functions are evaluated at runtime.
//
// Why use macros?
// Reduce repetition: Write once, use multiple times.
// Implement domain-specific languages: Create custom syntaxes for your needs.
// Powerful code generation: Automate tedious and repetitive coding tasks.


// Declarative Macros (macro_rules!)
// The most common type of macro is the declarative macro. These are written using macro_rules! and are used to define patterns that the Rust compiler matches and expands.

macro_rules! say_hello {
    () => {
        println!("Hellooo");
    };
}
// This macro replaces the say_hello!() with println!("Hello, Rustaceans!"); at compile time.

macro_rules!  repeat{
    ($x:expr ; $count:expr) => {
        for _ in 0..$count{
            println!("{}",$x);
        }
    };
}


// Procedural Macros
// Procedural macros are more powerful and complex than declarative macros. They allow you to manipulate Rust's Abstract Syntax Tree (AST), giving you the ability to transform code at a deeper level.
//
// There are three types of procedural macros:
//
// Derive macros: Used to automatically implement traits for structs or enums.
// Attribute macros: Apply attributes to functions, structs, or enums.
// Function-like macros: Create custom code generation patterns similar to function calls.


// Attribute Macros
// Attribute macros allow you to define custom attributes that can be applied to code items (e.g., structs, functions).

// #[proc_macro_attribute]
// pub fn my_attribute_macro(_attr: TokenStream, item: TokenStream) -> TokenStream {
//     // Your code transformation logic here
// }


// Derive Macros
// Derive macros are used when you want to automatically generate code to implement traits for structs or enums. For example, to serialize or deserialize data, you might use the #[derive(Serialize, Deserialize)] attribute.

#[derive(Debug)]
struct Book{
    name : String,
    author : String
}



// Function-like Macros
// Function-like macros look like regular function calls but are more flexible. They can accept any valid Rust code as input and output new code.

macro_rules! create_function {
    ($func_name : ident) => {
        fn $func_name(){
            println!("Function {:?} is called",stringify!($func_name));
        }
    };
}

// Macro Use Cases
// Macros are invaluable when you need to:
//
// Eliminate boilerplate: Write code that writes code!
// Simplify repetitive tasks: Macros are excellent for tasks that involve repetitive patterns, such as repetitive structures, function signatures, or trait implementations.
// Custom derive: Automatically implement traits for your types.
// Common use cases:
//
// Implementing logging.
// Simplifying serialization and deserialization.
// Defining domain-specific languages (DSLs).
// Reducing the repetition in test setups.

// When to Use Macros
// Macros are incredibly powerful but should be used judiciously. Consider using macros when:
//
// You have repetitive code patterns that need to be generated.
// You want to create domain-specific languages or custom syntaxes.
// You need to write generic code that operates over multiple types.


// Best Practices for Macros
// Keep it simple: Write macros that are easy to read and understand.
// Use functions if possible: If a function can achieve the same result, prefer it over a macro.
// Limit complexity: Avoid overly complex macros that are difficult to debug.
// Document your macros: Explain how the macro works and provide examples.




fn main() {
    say_hello!();
    repeat!(6;3);
    repeat!("Hiiii";2);

    let book = Book{
        name : "Something I Never told you".to_string(),
        author : "Shravya Binder".to_string()
    };
 
    println!("{:?}",book);

    create_function!(hello_rust);

    hello_rust();


    // Hands-On Challenge
    // Create a simple macro_rules! macro that takes input and generates repeated code.
    macro_rules! print_this {
        ($s:expr) => {
            println!("Printing -> {:?}",$s);
        };
    }
    
    print_this!("hiii");

    // Experiment with function-like macros and create one to simplify repeated calculations in a program.
    macro_rules! get_opr {
        ($opr:ident , $val1 : expr , $val2 : expr )=> {          
            match stringify!($opr) {
                "sum" => println!("Addition is : {:?}",$val1+$val2),
                "sub" => println!("Subtraction is : {:?}",$val1-$val2),
                _ => println!("unknown op"),
            }    
        };
    }
    get_opr!(sum,10,20);
    get_opr!(sub,20,10);
    get_opr!(mul,20,20);


    // Use a procedural macro from a crate like serde to automatically derive traits for a struct.
    use serde::{Serialize, Deserialize};

    #[derive(Serialize, Deserialize, Debug)]
    struct Point {
        x: i32,
        y: i32,
    }  

}



