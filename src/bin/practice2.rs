fn main(){
    let str1 = String::from("Famous");
    
    for val in 0..str1.len(){
        let fam = str1.chars().nth(val).unwrap();
        println!("The value of every index is:{}", fam);
    }
}