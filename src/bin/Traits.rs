// Note: A trait defines the functionality a particular type has and can share with other types. We can use traits to define shared behavior in an abstract way. We can use trait bounds to specify that a generic type can be any type that has certain behavior. Traits are similar to a feature often called interfaces in other languages, although with some differences.

// pub trait Summary {
//     fn summarize(&self) -> String;
// }

// struct User{
//     name: String,
//     age: u32,
// }

// impl Summary for User{
//     fn summarize(&self) -> String {
//         return format!("User: {} and I'm {} years old", self.name, self.age);
//     }
// }

// fn main() {
//     let user = User{
//         name: String::from("FamousRaj"),
//         age: 19,
//     };
//     println!("{}", user.summarize());
// }








// Traits: Traits as parameters

pub trait Summary {
    fn summarize(&self) -> String;
}

struct User{
    name: String,
    age: u32,
}

impl Summary as User {
    fn summarize(&self) -> String{
        format!("My name is {} and I'm {} years old", self.name, self.age);
    }
}

pub fn notify(item: &impl Summary){
    println!("Breaking news: {}", item.summarize());
}
fn main() {
    let user = User{
        name: String::from("Famous"),
        age : 19,
    };
    notify(&user);
}


