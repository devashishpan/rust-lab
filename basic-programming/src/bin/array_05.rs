// A bit complecated but let me explain it in simple terms.
// 2 arrays are given, along with there size.
// You need to equalize all elements in first array and to do that you need to use the same indexed number from 2nd
// array. Do it in minimum steps and we are good to go!!
//
// Easy Right !!
//
// Example ->
// Input ->
// 5
// 5 7 10 5 15
// 2 2 1 3 5
//

use std::io::{self, Write};

fn solve(n: usize, a: Vec<u64>, b: Vec<u64>) {
    let max_t = *a.iter().min().unwrap();
    let mut possible;
    //println!("{n} {max_t} {z}{:?} {:?} ", a, b);
    for target in (0..max_t + 1).rev() {
        let mut steps: u64 = 0;
        possible = true;
        for i in 0..n {
            let diff = a[i] - target;
            if diff == 0 {
                continue;
            }
            if (b[i] == 0) || (diff % b[i]) != 0 {
                println!("{steps}");
                println!(" h");
                possible = false;
                break;
            }
            steps = steps + diff / b[i];
        }
        if possible {
            println!("{}", steps);
            return;
        }
    }
    println!("-1");
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let num: usize = input.trim().parse().unwrap();
        input.clear();
        if stdin.read_line(&mut input).is_ok() {
            let a_arr: Vec<u64> = input
                .trim()
                .split_whitespace()
                .map(|n| n.parse::<u64>().unwrap())
                .collect();
            input.clear();
            if stdin.read_line(&mut input).is_ok() {
                let b_arr: Vec<u64> = input
                    .trim()
                    .split_whitespace()
                    .map(|n| n.parse::<u64>().unwrap())
                    .collect();
                solve(num, a_arr, b_arr);
            }
        }
    }
}
