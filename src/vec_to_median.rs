pub fn median(mut vec: Vec<u32>) -> u32 {
    vec.sort();
    if vec.len() % 2 == 0 {
        let mid = vec.len() / 2;
        (vec[mid] + vec[mid - 1]) / 2
    } else {
        vec[vec.len() / 2]
    }
}
