// An array is given. Condition is given. A resultant array is expected with maximum of the array highlighted.
// Condition -> Each term of resultant array is a special sum of array elements from given array.
// For a array of n elements,
// Special sum for index 1 = Sum{ a1 + (a2 + a3) + (a4 + a5 + a6) + ... + (... + a|n-1| + an) }
// and so on for each index when possible.
//
// Example ->
//
// Input ->
// 6
// 1 2 3 4 5 6
//
// Output ->
// [21, 9, 12, 15, 5, 6]
// Max -> 21
//
// Explanation ->
// r1 = 1+2+3+4+5+6 = 21
// r2 = 2+3+4 = 9
// r3 = 3+4+5 = 12
// r4 = 4+5+6 = 15
// r5 = 5
// r6 = 6
//
//

use std::io::{self, Write};

fn find_n(m: usize) -> usize {
    let m128 = m as u128;
    let l = ((1 + 8 * m128).isqrt() - 1) / 2;
    ((l * (l + 1)) / 2) as usize
}

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let n: usize = input.trim().parse().unwrap();
        input.clear();
        if stdin.read_line(&mut input).is_ok() {
            let arr: Vec<i64> = input
                .trim()
                .split_whitespace()
                .map(|n| n.parse().unwrap())
                .collect();
            let mut pref = vec![0i64; n + 1];
            for i in 0..n {
                pref[i + 1] = pref[i] + arr[i];
            }
            let mut max_sum = i64::MIN;
            let mut r_arr: Vec<i64> = Vec::with_capacity(n);
            for i in 0..n {
                let d = find_n(n - i);
                let current_sum = pref[i + d] - pref[i];
                r_arr.push(current_sum);
                if current_sum > max_sum {
                    max_sum = current_sum;
                }
            }
            println!("{:?}", r_arr);
            println!("Max -> {max_sum}");
        }
    }
}
