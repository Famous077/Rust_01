fn main() {
    // let a = [10,20,30,40];

    // for elements in a.iter(){
    //     println!("The elements is {}", elements);
    // }


    // for numbers in 1..10{
    //     println!("number is {}", numbers);
    // }

    let mut counter = 0;

    let result =  loop {
        counter += 1 ;
        
        if counter == 5{
            break counter;
        }
    };

    println!("The result is {}", result)
}