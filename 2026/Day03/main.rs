use std::collections::{HashMap};
use std::fs;

fn main() {
    let input = fs::read_to_string("src/input.txt").unwrap();
    let mut rows: HashMap<i32, Vec<i32>> = HashMap::new();
    
    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                rows.entry(r as i32).or_default().push(c as i32);
            }
        }
    }

    
    let l = rows.len();
    let mut count = 0;
    for (&ri, cols) in &rows {
        for c1_idx in 0..cols.len() {
            for c2_idx in c1_idx + 1..cols.len() {
                let c1 = cols[c1_idx];
                let c2 = cols[c2_idx];
        
                let s = c2 - c1;
                let tr = ri + s;
                // check lower corners
                if let Some(tc) = rows.get(&tr) {
                    if tc.contains(&c1) &&
                       tc.contains(&c2)
                    {
                        count += 1;
                    }
                }
                
            }
        }
    }
    println!("{count}")
}

// **logic**
// trees = set(...)
// for each row:
//     for each pair of trees in that row:
//         s = col2 - col1

//         check:
//         (row+s, col1)
//         (row+s, col2)

