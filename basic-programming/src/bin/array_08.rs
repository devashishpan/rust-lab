// We are counting ordered pairs in this one. An array is given with size n, just find (i,j) ordered pairs such that ->
//
// a[i] - a[j] / i - j = 1
// i!=j
//
// Example ->
// Input ->
// 3
// 1 2 3
//
// Output ->
// 6
//

use std::collections::HashMap;
use std::io::{self, Read};

fn count_ordered_pairs(arr: &[i64]) -> i64 {
    let mut freq: HashMap<i64, i64> = HashMap::new();
    for (i, v) in arr.into_iter().enumerate() {
        let key = v - (i as i64);
        *freq.entry(key).or_insert(0) += 1;
    }
    freq.values().map(|&c| c * (c - 1)).sum()
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.trim().split_whitespace();

    if let Some(n_str) = tokens.next() {
        let n: usize = n_str.parse().unwrap();
        let arr: Vec<i64> = tokens.take(n).map(|s| s.parse::<i64>().unwrap()).collect();

        println!("{}", count_ordered_pairs(&arr));
    }
}
