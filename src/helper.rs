use std::{
    fs::File,
    io::{BufRead, BufReader},
};

pub fn read_from() -> Vec<u32> {
    let f = File::open("input.txt").unwrap();
    let f = BufReader::new(f);

    f.lines()
        .map(|l| {
            let l = l.unwrap_or_default();
            l.parse().unwrap_or_default()
        })
        .collect()
}
