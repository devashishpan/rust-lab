//! Another Array manipulation problem. Its a 2-D one this time!!
//! Question -> Given a set of lines with '.' nand '#'. find the longest continues '#' in lines of each set.
//!
//! Input ->
//! 2
//! 2 15
//! .....####......
//! .....#.........
//! 7 9
//! ...###...
//! ...###...
//! ..#......
//! .####....
//! ..#......
//! ...#####.
//! .........
//!
//! Output ->
//! 4
//! 5
//!
//! Note :- This time the input will be from a input_array_02.txt file.

use std::fs;

fn main() {
    let content = fs::read_to_string("input-files/input_array_02.txt")
        .expect("failed to find file or failed to read!!");

    let mut lines = content.lines().filter(|l| !l.trim().is_empty());

    let count: usize = lines
        .next()
        .expect("File is empty")
        .trim()
        .parse()
        .expect("First line must be a valid positive integer.");

    for _i in 0..count {
        let mut nums = lines
            .next()
            .unwrap()
            .split(&[' ', ','])
            .map(|x| x.parse::<usize>().unwrap());
        let (x, _y): (usize, usize) = (nums.next().unwrap(), nums.next().unwrap());
        let mut arr = Vec::new();
        for _j in 0..x {
            let lin = lines.next().unwrap().replace(".", "").trim().len();
            arr.push(lin);
        }
        println!("{}", arr.iter().max().unwrap());
    }
}
