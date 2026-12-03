// TODO: Given a vector of integers, split it in two halves
//  and compute the sum of each half in a separate thread.
//  Don't perform any heap allocation. Don't leak any memory.

pub fn sum(v: Vec<i32>) -> i32 {
    let midpoint = v.len() / 2;
    let (v1, v2) = (&v[..midpoint], &v[midpoint..]);
    std::thread::scope(|s| {
        let handle1 = s.spawn(|| v1.iter().sum::<i32>() );
        let handle2 = s.spawn(|| v2.iter().sum::<i32>() );
        handle1.join().unwrap() + handle2.join().unwrap()
    })
}
