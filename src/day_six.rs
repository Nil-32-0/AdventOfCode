pub mod daysix {
    use std::collections::{HashMap, HashSet};

use crate::read_file::read_file;

    pub fn day_six(part_two: &String) {
        if part_two != "Y" {
            day_six_part_one();
        } else {
            day_six_part_two();
        }
    }

    fn day_six_part_one() {
        let input: String = read_file("dataSrc/daySix.txt");

        let mut connections: HashMap<i32, Vec<i32>> = HashMap::new();
        for line in input.split("\n") {
            let parts: Vec<&str> = line.split("-").collect();
            let base: i32 = parts.get(0).unwrap().parse().unwrap();
            for connected in parts.get(1).unwrap().split(",") {
                let mut connection_vec: Vec<i32> = connections.get(&base).or(Some(&Vec::new())).unwrap().clone();
                let connected_i: i32 = connected.parse().unwrap();
                connection_vec.push(connected_i);
                connections.insert(base, connection_vec.clone());
                connection_vec = connections.get(&connected_i).or(Some(&Vec::new())).unwrap().clone();
                connection_vec.push(base);
                connections.insert(connected_i, connection_vec.clone());
            }
        }

        while connections.len() > 1 {
            let mut removed_nodes: HashSet<i32> = HashSet::new();
            for (node, node_connections) in connections.iter() {
                if node_connections.len() != 4 {
                    removed_nodes.insert(*node);
                }
            }
            for node in removed_nodes.iter() {
                connections.remove(node);
            }
            for (node, node_connections) in connections.clone().iter() {
                for removed_node in removed_nodes.iter() {
                    if node_connections.contains(removed_node) {
                        let mut connection_vec: Vec<i32> = connections.get(node).unwrap().clone();
                        connection_vec.retain(|x| x != removed_node);
                        connections.insert(*node, connection_vec.clone());
                    }
                }
            }
        }

        println!("{:?}", connections);
    }

    fn day_six_part_two() {

    }
}