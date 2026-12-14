use std::f64;
use std::io;

fn main() {
    let num: u64 = 3;
    let name: &str = "devashish";
    let numbers: [u64; 3] = [1, 2, 3];
    println!("{num} I am {name}! ");
    for (n, i) in numbers.iter().enumerate().rev() {
        println!("{n} -> {i}");
    }
    let arr = [1, 2, 3, 4, 5];
    println!("{:#?}", arr);
    match arr.iter().max() {
        Some(m) => println!("{m}"),
        None => println!(""),
    }
    if let Some(n) = arr.iter().max() {
        println!("{n} in {:?}", arr);
    }
    let f = [1.1, 2.2, 3.3, 4.4];
    if let Some(n) = f.into_iter().reduce(f64::max) {
        println!("{n} in {:?}", f);
    }
    println!("Enter your Name :");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error!! Input!!");

    println!("I am {}!!", input.trim());

    println!("Enter your Age :");
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Error!! Input!!");
    let age: u64 = input.trim().parse().expect("Invalid type!!!");
    println!("I am {} years old!!", age);
}
