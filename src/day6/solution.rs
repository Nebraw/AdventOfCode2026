use std::collections::{HashMap, VecDeque};
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

type Graph = HashMap<usize, Vec<usize>>;
type GraphDist = HashMap<usize, HashMap<usize, usize>>;
fn read_lines<P>(filename: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn parse_line(line: &str, graph: &mut Graph) {
    let Some((node, neighbors)) = line.trim().split_once('-') else {
        return;
    };
    let node: usize = node.parse().unwrap();
    graph.entry(node).or_default();

    for neighbor in neighbors.split(',') {
        let neighbor: usize = neighbor.trim().parse().unwrap();
        graph.entry(node).or_default().push(neighbor);
        graph.entry(neighbor).or_default().push(node);
    }
}

fn bfs(graph: &Graph, start: usize, graphdist: &mut GraphDist) -> usize {
    let mut dist = HashMap::<usize, usize>::from([(start, 0)]);
    let mut visit = VecDeque::from([start]);
    let mut max_dist = 0;

    while let Some(node) = visit.pop_front() {
        let cdist = dist[&node];
        max_dist = max_dist.max(cdist);
        for &neighbor in &graph[&node] {
            if !dist.contains_key(&neighbor) {
                dist.insert(neighbor, cdist + 1);
                visit.push_back(neighbor);
            }
        }
    }
    graphdist.insert(start, dist);
    return max_dist;
}

fn compute_degree(graph: &Graph) -> Vec<usize> {
    let mut degree: Vec<usize> = Vec::new();
    for &node in graph.keys() {
        if graph[&node].len() == 2 {
            degree.push(node);
        }
    }
    return degree;
}

fn part1(graph: &Graph, graphdist: &mut GraphDist) -> usize {
    let mut min: usize = usize::MAX;
    let mut center: usize = 0;
    for &node in graph.keys() {
        let dist = bfs(graph, node, graphdist);
        if dist < min {
            min = dist;
            center = node;
        }
    }
    return center;
}

fn compute_coord(a: usize, b: usize, l: usize, n: usize, graphdist: &GraphDist) -> (i64, i64) {
    let da = graphdist[&a][&l] as i64;
    let db = graphdist[&b][&l] as i64;
    let n = n as i64;
    let x = (da - db + n) / 2;
    let y = (da + db - n) / 2;
    (x, y)
}

fn transform(t: usize, (x, y): (i64, i64)) -> (i64, i64) {
    match t {
        0 => (x, y),
        1 => (y, x),
        2 => (x, -y),
        3 => (y, -x),
        4 => (-x, y),
        5 => (-y, x),
        6 => (-x, -y),
        7 => (-y, -x),
        _ => unreachable!(),
    }
}
fn part2(corners: &Vec<usize>, graph: &GraphDist) -> (i64,i64) {
    
    let corner = corners[0];
    let dist = &graph[&corner];
    let mut min: usize = usize::MAX;
    let mut othercorner: usize = 0;
    for &node in corners{
        if node != corner {
            let d = dist[&node];
            if d < min {
                min = d;
                othercorner = node;
            }
        }
    }

    let coord_1 = compute_coord(corner, othercorner, 1, min, graph);
    let coord_2 = compute_coord(corner, othercorner, 2, min, graph);
    let coord_3 = compute_coord(corner, othercorner, 3, min, graph);
    let coord_2026 = compute_coord(corner, othercorner, 2026, min, graph);
    for t in 0..8 {
        let p1 = transform(t, coord_1);
        let p2 = transform(t, coord_2);
        let p3 = transform(t, coord_3);
        
        let d = (47 - p1.0,30 - p1.1);
        if (p2.0 + d.0, p2.1 + d.1)  == (29,59) && (p3.0 + d.0, p3.1 + d.1)  == (56,35)
            {   let p2026 = transform(t, coord_2026);
                return  (p2026.0 + d.0, p2026.1 + d.1);
            }
    }
    return (0,0);
}

pub fn solve() {
    let mut graph: Graph = HashMap::new();
    if let Ok(lines) = read_lines("./src/day6/day6.txt") {
        for line in lines.map_while(Result::ok) {
            parse_line(&line, &mut graph);
        }
    }
    let corners: Vec<usize> = compute_degree(&graph);
    let mut graphdist: GraphDist = HashMap::new();

    println!("Part 1: {}", part1(&graph, & mut graphdist));
    println!("Part 2: {:?}", part2(&corners, &graphdist));
}
