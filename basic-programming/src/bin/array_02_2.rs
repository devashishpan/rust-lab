//! Same Question! but a diffrent input method used.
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

use std::io::{self, Write};

fn main() {
    let mut content = String::new();

    let stdin = io::stdin();
    io::stdout().flush().unwrap();

    if stdin.read_line(&mut content).is_ok() {
        let count = content.trim().parse::<usize>().unwrap();

        for _i in 0..count {
            content.clear();
            let mut arr = Vec::new();
            if stdin.read_line(&mut content).is_ok() {
                let mut nums = content
                    .trim()
                    .split(&[' ', ','])
                    .map(|x| x.parse::<usize>().unwrap());
                let (x, _y): (usize, usize) = (nums.next().unwrap(), nums.next().unwrap());

                for _j in 0..x {
                    content.clear();
                    if stdin.read_line(&mut content).is_ok() {
                        let lin = content.trim().replace(".", "").trim().len();
                        arr.push(lin);
                    }
                }
            }

            println!("{}", arr.iter().max().unwrap());
        }
    }
}
