// Daniela Rigoli
// 2026 Day 3 part 2 - WIP
use std::collections::{HashMap};
use std::fs;
// O(n^2)
fn main() {
    let input = fs::read_to_string("src/input.txt").unwrap();
    let mut trees: Vec<(i32, i32)> = Vec::new();
    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.push((r as i32, c as i32));
            }
        }
    }
    //let mut d: Vec<i32> = Vec::new();
    let mut d: HashMap<i32, i32> = HashMap::new();
    // O(n^2)
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let dx = trees[i].0 - trees[j].0;
            let dy = trees[i].1 - trees[j].1;
            let s = dx * dx + dy * dy;
            *d.entry(s).or_insert(0) += 1;
        }
    }
    
    
    let mut count = 0;
    // O(n)
    for di in &d {
        count += di.1 / 4;
        if *di.1 > 4 {
            println!("{count} {0}", di.1);
        }
    }
    
    println!("{count}");
}

// **logic**
// trees
// for each pair calculate distance without square
// order
// count how many of groups with 4 equal elements we have

