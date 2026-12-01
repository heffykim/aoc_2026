use crate::helper;
use std::collections::HashMap;

fn part_one(s: &mut Vec<(&u32, &u32)>) {
    // desc
    s.sort_by(|e, f| f.1.cmp(e.1));
}

#[warn(dead_code)]
fn part_two(s: &mut Vec<(&u32, &u32)>) {
    // ascen
    s.sort_by(|e, f| e.1.cmp(f.1));
}

pub fn run() {
    let mut cache: HashMap<u32, u32> = HashMap::new();
    let parsed = helper::read_from();

    for int in parsed.iter() {
        cache.entry(*int).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut sorted = cache.iter().collect();
    part_one(&mut sorted);

    let product = sorted
        .iter()
        .take(3)
        .map(|l| *l.0)
        .reduce(|accum, e| accum * e)
        .unwrap();

    println!("the product of the three largest is {product}")
}
