fn main() {
    let mut my_string = String::from("Hello Famous");
    my_string = takes_ownership(my_string);
    println!("{}", my_string);

}

fn takes_ownership(some_string:String) -> String{
    return some_string;
}