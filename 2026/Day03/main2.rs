// Daniela Rigoli
// 2026 Day 3 part 2
use std::collections::{HashMap};
use std::fs;

#[derive(Clone, Copy)]
struct Tree(i32,i32);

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
            let s = dx * dx + dy * dy; // 
            // a      h = dx^2 + dy^2  
            // |  \h
            // . _ b
            d.entry(s).or_default().push((trees[i], trees[j]));
        }
    }
    
    let mut count = 0;
    
    for di in &d {
        if di.1.len() >= 2 {
            // pra cada duas distancias iguais verifica se tem 4 pontos 
            for i in 0..di.1.len(){
                for j in (i+1)..di.1.len(){
                    // se tem 4 pontos verifica se forma quadrado
                    let (p1, p2) = di.1[i];
                    let (p3, p4) = di.1[j];
                    
                    let mut d = Vec::new();
                    
                    let dx1 = p1.0 - p3.0;
                    let dy1 = p1.1 - p3.1;
                    d.push(dx1 * dx1 + dy1 * dy1);
                    
                    let dx2 = p2.0 - p3.0;
                    let dy2 = p2.1 - p3.1;
                    d.push(dx2 * dx2 + dy2 * dy2);
                    
                    let dx3 = p1.0 - p4.0;
                    let dy3 = p1.1 - p4.1;
                    d.push(dx3 * dx3 + dy3 * dy3);
                    
                    let dx4 = p2.0 - p4.0;
                    let dy4 = p2.1 - p4.1;
                    d.push(dx4 * dx4 + dy4 * dy4);
                    
                    if d[0] > 0 &&
                        d[0] == d[1] &&
                        d[1] == d[2] &&
                        d[2] == d[3]
                        {
                            count+=1; // valid square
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
// pra cada duas distancias iguais verifica se tem 4 pontos 
// se tem 4 pontos verifica se forma quadrado
