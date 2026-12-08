use std::collections::HashMap;
use std::fs;

type Point = (i64, i64);
type Coordinates = HashMap<String, Point>;
type From = HashMap<String, (String, Point)>;
type Between = HashMap<String, (String, String)>;

fn parse_point(s: &str) -> Point {
    let (x, y) = s.trim().split_once(',').unwrap();
    // `parse::<i64>` accepts a leading '+' or '-'
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn parse(input: &str) -> (Coordinates, From, Between) {
    let mut coordinates = Coordinates::new();
    let mut from = From::new();
    let mut between = Between::new();

    for line in input.lines() {
        let Some((name, rest)) = line.trim().split_once(" is ") else {
            continue;
        };
        let name = name.to_string();
        if let Some(point) = rest.strip_prefix("at ") {
            coordinates.insert(name, parse_point(point));
        } else if let Some(pair) = rest.strip_prefix("between ") {
            let (a, b) = pair.split_once(" and ").unwrap();
            between.insert(name, (a.trim().to_string(), b.trim().to_string()));
        } else if let Some((offset, base)) = rest.split_once(" from ") {
            from.insert(name, (base.trim().to_string(), parse_point(offset)));
        }
    }
    (coordinates, from, between)
}

/// Recursively resolves `name`, memoizing every computed location in `coordinates`.
fn resolve(name: &str, coordinates: &mut Coordinates, from: &From, between: &Between) -> Point {
    if let Some(&point) = coordinates.get(name) {
        return point;
    }

    let mut point = (0, 0);

    if let Some((base, (dx, dy))) = from.get(name) {
        let (x, y) = resolve(base, coordinates, from, between);
        point = (x + dx, y + dy);
    } 
    else
    { 

        let Some((a, b)) = between.get(name) else {panic!("{} \n {:?}", name, between)};
        let (ax, ay) = resolve(a, coordinates, from, between);
        let (bx, by) = resolve(b, coordinates, from, between);
        point = ((ax + bx) / 2, (ay + by) / 2);
    }

    coordinates.insert(name.to_string(), point);
    return point
}

pub fn solve() {
    let input = fs::read_to_string("./src/day7/day7.txt").unwrap();
    let (mut coordinates, from, between) = parse(&input);
    let (x, y) = resolve("SHOVEL", &mut coordinates, &from, &between);
    println!("{},{}", x, y);
    let (x, y) = resolve("X", &mut coordinates, &from, &between);
    println!("{},{}", x, y);
}
