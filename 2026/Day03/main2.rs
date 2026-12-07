// Daniela Rigoli
// 2026 Day 3 part 2
use std::collections::{HashMap};
use std::fs;

#[derive(Clone, Copy)]
struct Tree(i32,i32);
// O(n^2)
fn main() {
    let input = fs::read_to_string("src/input.txt").unwrap();
    let mut trees: Vec<Tree> = Vec::new();
    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.chars().enumerate() {
            if ch == '#' {
                trees.push(Tree(r as i32, c as i32));
            }
        }
    }
    //let mut d: Vec<i32> = Vec::new();
    // distance, p1, p2
    let mut d: HashMap<i32, Vec<(Tree, Tree)>> = HashMap::new();
    // O(n^2)
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let dx = trees[i].0 - trees[j].0;
            let dy = trees[i].1 - trees[j].1;
            let s = dx * dx + dy * dy;
            d.entry(s).or_default().push((trees[i], trees[j]));
        }
    }
    
    let mut count = 0;
    // O(n)
    for di in &d {
        if di.1.len() > 4 {
            // identifica se na lista tem pelo menos 4 pontos que se conectam com a mesma distancia
            // verifica as diagonais e se fechar soma 1
        }
    }
    
    println!("{count}");
}

// **logic**
// trees
// for each pair calculate distance without square
// count how many of groups with 4 equal elements we have

