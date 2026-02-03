// 1. Iterating using for loop
// fn main() {
//     let nums = vec![1,2,3,4,5];

//     for value in nums{
//         println!("The value is {}", value);
//     }
// }


// 2. Iterating after creating an `Iterator`: The iter() method in rust provides a way to iterate over the elements of a collection by borrowing them. -> you can't mutate the variables since we have an immutable reference to the internal elements.


// fn main(){
//     let num = vec![1,2,3,4];
//     let iter = num.iter(); //This means I'm borrowing the value from the num vector.

//     for value in iter{
//         println!("{}", value);
//     }
// }



// 3. iter_mut is used to borrowing element mutablly then we can use iter_mut() fnc

// fn main () {
//     let mut nums = vec![1,2,3,4,5];
//     let iter = nums.iter_mut();

//     for value in iter{
//         *value = *value + 1; 

//     }
//     println!("{:?}", nums);
// }


//4. Iterating using `.next`
// here iter.next will return option : Some val or None

// fn main() {
//     let mut nums = vec![1,2,3,4];
//     let mut iter = nums.iter();

//     while let Some(val) = iter.next(){
//         println!("{}", val);
//     }

// }


//5. Intolter : The into iterator trait is used to convert a collection into an iterator that takes ownership of the collection. 

// useful when : 1. you no longer need the original collection.  2. when you need to squeeze performance benefits by transferring ownership {avoiding references}.


// fn main() {
//     let nums = vec![1,2,3,4,5];
//     let iter = nums.into_iter();

//     for value in iter{
//         println!("{}", value);
//     }
// }




// 1. iter -> if you want immutable references to the inner variables and don't want to tranfer ownership.

// 2. itermut -> if you want mutable references to the inner variables and don't want to tranfer ownership.

// 3. Intolter -> if you want to move the variables into the iterator and don't want to use it afterwards.


//Consuming adapters: Methods that call next are called consuming adaptors, because calling them uses up to the iterator.

// fn main() {
//     let v1 = vec![1,2,3,4,5];
//     let v1_iter = v1.iter();
//     let total:i32 = v1_iter.sum(); //It consumer the iterator not vector. Once used we can't used it again.Here, sum fuc takes the ownership of self (v1_iter).

//     println!("sum is :{}", total);

//     // assert_eq!(total, 6);
//     // let sum2: i32 = v1_iter.sum(); // sum iterator has been used above.So, we can't used it again. It will throw error.
// }



// Iterator adapters are methods defined on the iterator trait that don't consume the iterator. Instead, they produce different iterators by changing some aspect of the original iterator.

// fn main() {
//     let v1 = vec![1,2,3,4,5];
//     let iter = v1.iter();
//     let iter2 = iter.map(|x| x+1);
//     for x in iter2{
//         println!("{}", x);
//     }
//     println!("{:?}", v1);
// }



// Question no: 1  filter the old value of vector and the twice it using map and then retrun it in the form of vector.

fn main() {
    let v1 = vec![1,2,3,4,5];
    let iter = v1.iter().filter(|x| *x%2 == 1).map(|x| x*2);
    let v2: Vec<i32> = iter.collect();

    println!("{:?}", v2);
}