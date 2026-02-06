use std::io;

fn main() {
    let tup = (500, 6.4, 1);
    let (x, _, _) = tup;
    println!("The value of x is {x}");

    println!("The third value of tup is {}", tup.2);

    // array
    let a = [1, 2, 3];
    let b = [3; 5]; // length 5 all threes
    let c: [i32; 5] =  [1, 2, 3, 4, 5];

    println!("Please enter an array index:");
    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read line");
    
    let index: usize = index.trim().parse().expect("Index is not a number");
    let element = a[index];

    println!("The value of the element at index {index} is: {element}");


}

fn five() -> i32 {
    5
}
