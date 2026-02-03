enum Shape{
    Circle(f64),
    Rectangle(f64,f64),
    Square(f64),
}

fn main(){
    let rect = Shape::Rectangle(2.5,3.5);
    println!("The value of the Rectangle is: {}", calculate_area(rect));
    let circle = Shape::Circle(6.5);
    calculate_area(circle);
    let square = Shape::Square(5.5);
    calculate_area(square);

}

fn calculate_area(shape:Shape) ->f64{
    match shape {
        Shape::Circle(r) => 3.14*r*r, 
        Shape::Rectangle(a,b) => a*b,
        Shape::Square(a) => a*a
    }
}