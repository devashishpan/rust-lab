// Same as the data_manipulation_01 but this time the input is from stdin.
//
use std::{
    io::{self, Write},
    ops::AddAssign,
};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let cases: usize = input.trim().parse().unwrap();
        input.clear();

        for _ in 0..cases {
            if stdin.read_line(&mut input).is_ok() {
                let mut parts = input.split_whitespace().filter(|s| !s.trim().is_empty());
                //println!("{:?}", parts);
                let (p1, p2): (u64, u64) = (
                    parts
                        .next()
                        .expect("Missing first string")
                        .parse()
                        .expect("Not a number"),
                    parts
                        .next()
                        .expect("Missing second string")
                        .parse()
                        .expect("Not a number"),
                );
                input.clear();
                if stdin.read_line(&mut input).is_ok() {
                    let pairs: usize = input.trim().parse().unwrap();
                    input.clear();
                    let mut first: u64 = 0;
                    let mut second: u64 = 0;

                    for _ in 0..pairs {
                        if stdin.read_line(&mut input).is_ok() {
                            let mut part =
                                input.split_whitespace().filter(|s| !s.trim().is_empty());

                            let (v1, v2): (u64, u64) = (
                                part.next()
                                    .expect("Missing first string")
                                    .parse()
                                    .expect("Not a number"),
                                part.next()
                                    .expect("Missing second string")
                                    .parse()
                                    .expect("Not a number"),
                            );
                            first.add_assign(v1);
                            second.add_assign(v2);
                            input.clear();
                        }
                    }
                    let cost1 = (p1 * first) + (p2 * second);
                    let cost2 = (p2 * first) + (p1 * second);

                    if cost1 > cost2 {
                        println!("{cost2}");
                    } else {
                        println!("{cost1}");
                    }
                }
            }
        }
    }
}
