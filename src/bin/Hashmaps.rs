// Notes: Hashmaps stores a key value pair in rust. Similar to objects in JS. Dict in python and Hashmaps in Java 

use std::collections::HashMap;

fn main(){
    let mut users= HashMap::new();
    users.insert(String::from("FamousRajBhat"), 19);
    users.insert(String::from("PrakharKulshrestha"), 21);

    let first_user_age = users.get("FamousRajBhat"); //Option<i32>

    match first_user_age {
        Some(age) => println!("Age is {}", age),
        None => println!("User not found in the db.")

    }

}