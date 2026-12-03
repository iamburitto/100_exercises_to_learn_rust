// TODO: Given a vector of integers, leak its heap allocation.
//  Then split the resulting static slice into two halves and
//  sum each half in a separate thread.
//  Hint: check out `Vec::leak`.

use std::thread;

pub fn sum(v: Vec<i32>) -> i32 {
    let v: &'static mut [i32] = v.leak();
    let mid = v.len()/2;
    let (v1, v2) = v.split_at(mid);
    let handle1 = thread::spawn(move || v1.iter().sum::<i32>());
    let handle2 = thread::spawn(move || v2.iter().sum::<i32>());
    handle1.join().unwrap() + handle2.join().unwrap()
}
