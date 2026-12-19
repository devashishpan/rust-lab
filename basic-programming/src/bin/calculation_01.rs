// This one is easy just calculate and compare.
//
// Question -> Given length l, find if the frames are of correct length.
// if W or H is < L, then print "UPLOAD ANOTHER"
// else if W and H are equal then print "ACCEPTED", else print "CROP IT"
// Input ->
// 180
// 3
// 640 480
// 120 300
// 180 180
//
// Output ->
// CROP IT
// UPLOAD ANOTHER
// ACCEPTED
//

use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let len: u64 = input.trim().parse().unwrap();
        input.clear();
        if stdin.read_line(&mut input).is_ok() {
            let nums: u64 = input.trim().parse().unwrap();
            for _i in 0..nums {
                input.clear();
                if stdin.read_line(&mut input).is_ok() {
                    let t = input.trim().split(" ");
                    let mut iter = t.into_iter();
                    let w: u64 = iter.next().unwrap().parse().unwrap();
                    let h: u64 = iter.next().unwrap().parse().unwrap();

                    if (w < len) | (h < len) {
                        println!("UPLOAD ANOTHER");
                    } else {
                        if w == h {
                            println!("ACCEPTED")
                        } else {
                            println!("CROP IT")
                        }
                    }
                }
            }
        }
    }
}
