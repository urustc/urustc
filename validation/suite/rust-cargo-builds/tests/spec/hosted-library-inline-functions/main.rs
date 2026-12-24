use shapes::{Shape, Square};

fn main() {
    println!("{} {}", shapes::double(4), between::quadruple(5));
    println!("{} {} {}", shapes::count(), between::count_twice(), shapes::count());
    println!("{:?} {}", shapes::STEPS.map(|step| step(7)), (shapes::FIRST)(8));

    let square = Square(3);
    println!("{:?} {}", square.clone(), square == Square(4));
    let shapes: [Box<dyn Shape>; 2] = [Box::new(square), shapes::unit()];
    for shape in &shapes {
        println!("{} {}", shape.area(), shape.twice());
    }
}
