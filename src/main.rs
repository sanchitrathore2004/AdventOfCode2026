use std::collections::HashMap;
use std::io::{self, Read};

fn main() {
    println!("AOC'26 init");
    // day_one_a();
    // day_one_b();
    // day_two_a();
    // day_two_b();
    day_three_a();
}

fn day_one_a() {
    let mut input = String::new();
    let mut map: HashMap<i128, i128> = HashMap::new();
    let mut frequency: Vec<(i128, i128)> = Vec::new();
    
    io::stdin().read_to_string(&mut input).unwrap();
    
    let nums: Vec<i128> = input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    for num in &nums {
        map.insert(*num, map.get(&num).unwrap_or(&0) + 1);
    }

    for (num, count) in map.iter() {
        frequency.push((*count, *num));
    }

    frequency.sort_by_key(|x| std::cmp::Reverse(x.0));

    let answer:i128 = frequency.get(0).unwrap().1 * frequency.get(1).unwrap().1 * frequency.get(2).unwrap().1;

    println!();

    println!("Answer: {}", answer);

    return;
}

fn day_one_b() {
    let mut input = String::new();
    let mut map: HashMap<i128, i128> = HashMap::new();
    let mut frequency: Vec<(i128, i128)> = Vec::new();
    
    io::stdin().read_to_string(&mut input).unwrap();
    
    let nums: Vec<i128> = input.split_whitespace().map(|x| x.parse().unwrap()).collect();
    for num in &nums {
        map.insert(*num, map.get(&num).unwrap_or(&0) + 1);
    }

    for (num, count) in map.iter() {
        frequency.push((*count, *num));
    }

    frequency.sort_by_key(|x| x.0);

    let answer:i128 = frequency.get(0).unwrap().1 * frequency.get(1).unwrap().1 * frequency.get(2).unwrap().1;

    println!();

    println!("Answer: {}", answer);

    return;
}

fn day_two_a() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let s: String = input.split_whitespace().next().unwrap_or("").into();

    let mut answer: i32 = 0;
    let mut map: HashMap<char, i32> = HashMap::new();
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut curr: i32 = 0;
    for ch in s.chars() {
        let next = map.get(&ch).unwrap();
        if *next > curr {
            answer = answer + *next -curr;
        }
        else {
            answer = answer + 5 - curr + *next + 1;
        }
        curr = *next;
    }

    println!();
    println!("Answer: {}", answer);

    return ;
}

fn day_two_b() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let s: String = input.split_whitespace().next().unwrap_or("").into();

    let mut hashmap: HashMap<char, i32> = HashMap::new();

    for ch in s.chars() {
        hashmap.insert(ch, hashmap.get(&ch).unwrap_or(&0) + 1);
    }

    let mut new_input: String = String::new();

    let chars: Vec<char> = vec!['r', 'v', 'b', 'g', 'y', 'o'];

    for ch in chars {
        for _ in 0..*hashmap.get(&ch).unwrap_or(&0) {
            new_input.push(ch);
        }
    }

    let mut answer: i32 = 0;
    let mut map: HashMap<char, i32> = HashMap::new();
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);

    let mut curr: i32 = 0;
    for ch in new_input.chars() {
        let next = map.get(&ch).unwrap();
        if *next > curr {
            answer = answer + *next -curr;
        }
        else {
            answer = answer + 5 - curr + *next + 1;
        }
        curr = *next;
    }

    println!();
    println!("Answer: {}", answer);

}


fn day_three_a(){
    let mut input: String = String::new();

    io::stdin().read_to_string(&mut input).unwrap();

    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut answer: i32 = 0;

    let n = grid.len();
    let m = grid[0].len();

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == '#' {
                for x in j+1..m {
                    if grid[i][x] == '#' {
                        let difference = x-j;
                        if (i+difference < n && j+difference < n && grid[i+difference][j+difference] == '#') && (i+difference < n && grid[i+difference][j] == '#') {
                            answer = answer + 1;
                        }
                    }
                }
            }
        }
    }
    println!();
    println!("Answer: {}", answer);
}