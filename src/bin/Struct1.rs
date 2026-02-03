// Create a struct Circle
// Add:
// radius: f64
// area()
// diameter()
// new(radius: f64)
// Use two impl blocks

// Call all methods in main

struct Circle{
    radius: i32,
    height: i32,
    width: i32,
}

impl Circle{
    fn area(&self)-> i32{
        return 3 * self.radius * self.radius
    }

    fn rectangle(&self)->i32{
        return self.width*self.height
    }
}
fn main(){
    let info = Circle{
        radius: 10,
        width : 20,
        height: 5,
    };
    println!("The area of rectangle is {}", info.rectangle());
    println!("The area of rectangle is {}", info.area());
}
