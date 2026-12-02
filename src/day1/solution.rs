use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub fn execute() {
    // File hosts.txt must exist in the current path
    /*
    if !dict.contains_key(&line) {
                dict.insert(line, 1);
            }
            else {
                let count: i32 = *dict.get(&line).unwrap();
                dict.insert(line, count + 1);
           }
    */
    if let Ok(lines) = read_lines("./src/day1/day1.txt") {
        let mut dict: HashMap<String, i32> = HashMap::new();
        for line in lines.map_while(Result::ok) {
            *dict.entry(line).or_insert(0) += 1;
        }
        compute_three_most_values(&dict);
        compute_three_least_values(&dict);
    }
}

//fn display_dict(dict: &HashMap<String, i32>) {
//    for (key, value) in dict.iter() {
//        println!("Value: {}, Count: {}", key, value);
//    }
//}
// The output is wrapped in a Result to allow matching on errors.
// Returns an Iterator to the Reader of the lines of the file.
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn compute_three_most_values(dict: &HashMap<String, i32>) {
    let mut heap = BinaryHeap::with_capacity(4);
    for (key, value) in dict.iter() {
        heap.push(Reverse((*value, key)));
        if heap.len() > 3 {
            heap.pop();
        }
    }
    let mut count: i64 = 1;
    while let Some(Reverse((_value, key))) = heap.pop() {
        count *= key.parse::<i64>().unwrap();
    }
    println!("The compute most common values are: {}", count);
}

fn compute_three_least_values(dict: &HashMap<String, i32>) {
    let mut heap = BinaryHeap::with_capacity(4);
    for (key, value) in dict.iter() {
        heap.push((*value, key));
        if heap.len() > 3 {
            heap.pop();
        }
    }
    let mut count: i64 = 1;
    while let Some((_value, key)) = heap.pop() {
        count *= key.parse::<i64>().unwrap();
    }
    println!("The compute least common values are: {}", count);
}
