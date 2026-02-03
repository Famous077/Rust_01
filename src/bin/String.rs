// fn main() {
//     let mut name = String::from("FamousRaj");
//     name.push_str("Bhat");
//     println!(" ", name);

//     name.replace_range(8..name.len(), " ");
//     println!("Name is {}", name);
// }


// fn first_word(str: String) -> String{
//         let mut ans = String::from(" ");
//         for i in str.chars(){
//             if i == ' '{
//                 break;
//         }
//         ans.push_str(&i.to_string());
//     }
//     return ans;
// }

// fn main(){
//     let name = String::from("Hello world");
//     let ans = first_word(name);
//     println!("Ans is: {}", ans);
// }


// note: Ownership rule -> you can have multiple immutable references. but, if you have a mutable reference, you can't have other mutable/immutable references.

fn main(){
        let word = String::from("Hello world");
        // let word2 = &word[0..5]; word2 is an immutable reference to name
        // println!("{}", word2);

        let mut space_index = 0;
        for i in word.chars(){
            if i == ' '{
                break;
        }
        space_index = space_index + 1;

    }
    let ans = &word[0..space_index];
    println!("ans is {}", ans);
}