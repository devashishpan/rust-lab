// Now the last problem was technically a string manipulation question but i uesd regex to solve it.
// lets us string manipulatino ot solve it...
//
// Question -> Given a vehicle tag. use the below rules to confirm its validity :-
// 1. The consecutive numbers in  the tag add up to an even number.
// 2. The tag must not contain any [ A , E , I , O , U , Y ].
//
// Example ->
// Input :- 21D173-44
// Output :- invalid
//
// Input :- 22G135-77
// output :- 'valid'
//

use std::io::{self, Write};
use std::process::exit;

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let tag = input.trim();

        if tag.contains(['A', 'E', 'I', 'O', 'U', 'Y']) {
            println!("invalid");
            exit(0);
        } else {
            let tag_arr: Vec<_> = tag
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .collect();
            for i in tag_arr {
                let temp: Vec<u32> = i.split("").filter_map(|s| s.parse().ok()).collect();
                for j in 0..temp.len() - 1 {
                    if (temp[j] + temp[j + 1]) % 2 != 0 {
                        println!("invalid");
                        exit(0);
                    }
                }
            }
            println!("valid")
        }
    }
}
