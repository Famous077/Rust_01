fn main() {
    let gam = greatest_num(5, 7, 9);
    println!("The greatest number: {}", gam);
}

fn greatest_num (x:i32, y:i32, z:i32) -> i32{
    if x > y && y > z{
        return x;
    } else if y > x && x > z {
        return y;
    }else{
        return z;
    }
}