// A value distribution problem for a 1-D array.
// Given array length and window size, redistribute the values tin the array in such a way that the resultant sum of
// absolute values of each element is minimized.
//
// Example ->
// Input ->
// 3 1
// 3 -1 -2
//
// Output ->
// 4
//
//
use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let temp: Vec<usize> = input
            .trim()
            .split_whitespace()
            .map(|m| m.parse().unwrap())
            .collect();
        let n = temp[0];
        let k = temp[1];

        input.clear();
        if stdin.read_line(&mut input).is_ok() {
            let mut rem: Vec<i64> = input
                .trim()
                .split_whitespace()
                .map(|m| m.parse().unwrap())
                .collect();

            let mut j: usize = 0;
            for i in 0..n {
                if rem[i] <= 0 {
                    continue;
                }
                if j < i.saturating_sub(k) {
                    j = i.saturating_sub(k);
                }
                let limit = (n - 1).min(i + k);
                while rem[i] > 0 && j <= limit {
                    if rem[j] >= 0 {
                        j += 1;
                        continue;
                    }
                    let transfer = rem[i].min(-rem[j]);
                    rem[i] -= transfer;
                    rem[j] += transfer;
                }
            }
            println!("{}", rem.iter().map(|x| x.abs()).sum::<i64>());
        }
    }
}
