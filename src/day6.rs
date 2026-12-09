use std::collections::{BTreeMap, BTreeSet, VecDeque};

// Takes graph in input of form 
// node_number->connected_node1,connected_node2
fn parse_graph(input_lines: &[String]) -> BTreeMap<i64, BTreeSet<i64>> {
    let mut graph: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
    for line in input_lines.iter() {
        let split = line.split_once("-").unwrap();
        let node_num: i64 = split.0.parse().unwrap();
        let connected_nodes: Vec<i64> = split.1
            .split(",")
            .map(|s| s.parse::<i64>().unwrap())
            .collect();

        // Insert into the graph the left hand side node number
        // with all the connected node numbers on the right hand side
        graph.entry(node_num).or_default().extend(connected_nodes.iter());

        // Now in the other direction, make sure all the right hand side
        // connected nodes have in their connections list the current left hand node
        // number.
        for n in connected_nodes {
            graph.entry(n).or_default().insert(node_num);
        }
    }
    return graph;
}

// Use depth first search (DFS) to find the max depth for this start node
fn max_depth(graph: &BTreeMap<i64, BTreeSet<i64>>, start_node: i64) -> i64 {
    let mut distances = BTreeMap::new();
    let mut queue = VecDeque::new();

    distances.insert(start_node, 0);
    queue.push_back(start_node);

    while let Some(node) = queue.pop_front() {
        let distance = distances[&node];

        if let Some(neighbors) = graph.get(&node) {
            for &neighbor in neighbors {
                if let std::collections::btree_map::Entry::Vacant(entry) =
                    distances.entry(neighbor)
                {
                    entry.insert(distance + 1);
                    queue.push_back(neighbor);
                }
            }
        }
    }

    return distances.values().copied().max().unwrap_or(0);
}

fn graph_center(graph: &BTreeMap<i64, BTreeSet<i64>>) -> i64 {
    return *graph
        .iter()
        .min_by_key(|(node_num, _)| max_depth(graph, **node_num))
        .map(|(node_num, _)| node_num)
        .unwrap();
}


pub fn day6_part1(input_lines: &[String]) -> i64 {
    let graph = parse_graph(input_lines);

    for node in &graph {
        println!("Node num {} has {} connected nodes - {:?}", node.0, node.1.len(), node.1);
    }

    return graph_center(&graph);
}