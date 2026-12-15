//! Manipulation of input data to create correct output is an important skill.
//! Lets check it with this excersize!!
//!
//! Question -> Given groups of boys and girls. The teacher is required to arrange them into specified number of pairs,
//! but not every group has to contain both genders. As they are going to see a cricket match, costs of seats come in pair.
//! but changes according to who goes to collect them first.
//! Given the price of seats and number of pairs find a way to minimize the costs for each case.
//!
//! Input ->
//! 2 -> Number of cases.
//! 9 6 -> Costs seats.
//! 10
//! 1 1
//! 1 1
//! 0 1
//! 0 0
//! 0 1
//! 0 0
//! 0 1
//! 0 1
//! 1 1
//! 0 0
//! 1 9
//! 10
//! 0 1
//! 0 0
//! 0 0
//! 0 1
//! 1 0
//! 0 1
//! 0 1
//! 0 0
//! 0 1
//! 0 0
//!
//! Output ->
//!
//! 69
//! 14
//!

use std::{fs, ops::AddAssign};

fn main() {
    let content =
        fs::read_to_string("input_data.txt").expect("failed to find file or failed to read!!");

    let mut lines = content.lines().filter(|l| !l.trim().is_empty());

    let cases: usize = lines
        .next()
        .expect("File is empty")
        .trim()
        .parse()
        .expect("First line must be a valid positive integer.");

    for _ in 0..cases {
        let line = lines.next().expect("Missing line");
        let mut parts = line.split([' ', ',']).filter(|s| !s.trim().is_empty());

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
        let pairs: usize = lines
            .next()
            .expect("File is empty")
            .trim()
            .parse()
            .expect("First line must be a valid positive integer.");

        let mut first = 0;
        let mut second = 0;

        for _ in 0..pairs {
            let line = lines.next().expect("Missing line");
            let mut parts = line.split([' ', ',']).filter(|s| !s.trim().is_empty());

            let (v1, v2): (u64, u64) = (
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
            first.add_assign(v1);
            second.add_assign(v2);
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
