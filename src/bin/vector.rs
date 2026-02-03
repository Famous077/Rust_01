fn main(){
    let mut vec = Vec::new();
    vec.push(1);
    vec.push(2);
    vec.push(3);
    vec.push(4);
    println!("{:?}", even_filter(vec));
}

fn even_filter(vec:Vec<i32>) -> Vec<i32>{
    let mut new_vec = Vec::new();
    for val in vec{
        if val%2 == 0{
            new_vec.push(val);
        }
    }
    return new_vec;
}


// Different way to define Vector is given below: 

// fn main() {
//     let my_vec = vec![1,2,3,4,5];
//     println!("The vector elements are {:?}", my_vec);
// }


//Vectors allow you to store more than one value in a single data structure that pulls all the values next to each other in memory. It's is a struct itself. (:?) -> debug trait . It stored in the heap