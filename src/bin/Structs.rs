struct Rect{
    width:i32,
    height:i32,
}

// implementing structs
impl Rect {
    fn area(&self)->i32{
        return self.width*self.height
    }
}
fn main(){
    let rect = Rect{
        width: 20,
        height: 10, 
    };

    println!("The area of rectangle is {}.", rect.area());
}