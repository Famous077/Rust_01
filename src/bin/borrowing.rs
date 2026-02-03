fn main () {
    let mut s1 = String::from("Hello");
    update_str(&mut s1);
    println!("Run successfully...!!")
}

fn update_str(str:&mut String){
    str.push_str("World");
}