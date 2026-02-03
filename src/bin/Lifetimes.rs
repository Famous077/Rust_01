fn longest <'a> (first: &'a str, second: &'a str) -> &'a str{
    if first.len() > second.len(){
        return first;
    }else{
        return second;
    }
}
fn main() {
    let longest_str;
    let str1 = String::from("small");

    {
        let str2 = String::from("longer");
        longest_str = longest(&str1,&str2); // live long enough = lifetime of return value ends

    }

    println!("The longest string is {}", longest_str);
}

// Note : It says that the 'return type' will be valid as long as both the arguments are valid. Or More technically, the shorter lifetimes is what the return typo will have.