// Given an array of size N and L, R limits. find the number of unordered pairs (i,j) such that ->
//
// -> L<= a[i] + a[j] <= R
// -> a[i] xor a[j] is odd.
//
//Example ->
//Input ->
// 4 2 10
// 1 2 3 4
//
//Output ->
// 4
//

use std::io::{self};

fn at_most(evens: &[i64], odds: &[i64], k: i64) -> usize {
    let mut total = 0;
    let mut i = 0;
    let mut j = odds.len() - 1;
    while (i < evens.len()) && (j > 0) {
        if evens[i] + odds[j] <= k {
            total += j + 1;
            i += 1
        } else {
            j -= 1;
        }
    }
    total
}

fn main() {
    let mut input = String::new();
    let stdin = io::stdin();
    if stdin.read_line(&mut input).is_ok() {
        let n: Vec<i64> = input
            .trim()
            .split_whitespace()
            .map(|c| c.parse().unwrap())
            .collect();
        input.clear();
        if stdin.read_line(&mut input).is_ok() {
            let arr: Vec<i64> = input
                .trim()
                .split_whitespace()
                .map(|c| c.parse().unwrap())
                .collect();
            let mut evens: Vec<i64> = Vec::new();
            let mut odds: Vec<i64> = Vec::new();
            for i in 0..n[0] as usize {
                if arr[i] % 2 == 0 {
                    evens.push(arr[i]);
                } else {
                    odds.push(arr[i]);
                }
            }
            evens.sort();
            odds.sort();
            println!(
                "{}",
                at_most(&evens, &odds, n[2]) - at_most(&evens, &odds, n[1] - 1)
            );
        }
    }
}
