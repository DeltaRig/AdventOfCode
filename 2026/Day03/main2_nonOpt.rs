// Daniela Rigoli
// 2026 Day 3 part 2
use std::collections::{HashMap};
use std::fs;

pub fn valid_square(p1: (i32, i32), p2: (i32, i32), p3: (i32, i32), p4: (i32, i32)) -> bool {
    let ps = vec![p1,p2,p3,p4];
    let mut d = Vec::new();
    
    // calculate all diogonals
    for i in 0..ps.len() {
        for j in (i + 1)..ps.len() {
            let dx = ps[i].0 - ps[j].0;
            let dy = ps[i].1 - ps[j].1;
            d.push(dx * dx + dy * dy); // dx.pow(2) + dy.pow(2)
        }
    }
    d.sort(); // [s, s, s, s, d, d]
    if d[0] > 0 &&
        d[0] == d[1] &&
        d[1] == d[2] &&
       // d[2] == d[3] && no need this verification
        d[4] == d[5] {
        return true;
    } else {
        return false;
    }
}
  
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
    
    let mut count = 0;
    // O(n^4)
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            for k in (j + 1)..trees.len() {
                for l in (k + 1)..trees.len() {
                    if(valid_square(trees[i], trees[j], trees[k], trees[l])){
                        count+=1;    
                    }
                }
            }
        }
    }
    
    
    
    println!("{count}");

}

// **logic**
// trees
// for each pair calculate distance without square
// count how many of groups with 4 equal elements we have

