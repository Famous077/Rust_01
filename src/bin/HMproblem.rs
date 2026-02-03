use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert("Alice", 20);
    scores.insert("Famous", 19);
    scores.insert("Prakhar", 20);

    println!("Iterating over key-value pairs:");
    for (key, value) in scores.iter(){
        println!("{}:{}", key, value);
    }


    println!("\n Iterating over mutable key-value pairs:");
    for(key, value) in scores.iter_mut(){
        *value += 10;
        println!("{}:{}", key, value);
    }
}