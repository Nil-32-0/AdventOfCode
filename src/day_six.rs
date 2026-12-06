pub mod daysix {
    use std::collections::{HashMap, HashSet} ;
    use nalgebra::{Matrix2, Vector2};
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

    #[derive(PartialEq, Eq, Debug, Clone, Copy)]
    enum DIRECTION {
        NORTH,
        SOUTH,
        EAST,
        WEST,
        UNKNOWN
    }

    #[derive(PartialEq, Eq, Debug, Clone)]
    struct GridPoint {
        id: i32,
        connections: HashMap<i32, DIRECTION>
    }

    fn path(map: &HashMap<i32, GridPoint>, point_a: &GridPoint, point_b: &GridPoint) -> Vec<i32> {
        let mut path: HashMap<i32, i32> = HashMap::new();
        let mut found: bool = false;
        let mut edge: HashSet<i32> = HashSet::new();
        edge.insert(point_a.id);
        path.insert(point_a.id, -1);
        while !found {
            let mut new_edge: HashSet<i32> = HashSet::new();
            for point in edge.iter() {
                for (point_id, _direction) in map.get(point).unwrap().connections.iter() {
                    let new_point: &GridPoint = map.get(point_id).unwrap();
                    if !path.contains_key(&new_point.id) {
                        path.insert(new_point.id, *point);
                        new_edge.insert(new_point.id);
                        if new_point.id == point_b.id {
                            found = true;
                        }
                    }
                }
            }
            edge = new_edge;
        }
        let mut path_backtrace: Vec<i32> = Vec::new();
        let mut last_id: i32 = point_b.id;
        while last_id != -1 {
            path_backtrace.push(last_id);
            last_id = *path.get(&last_id).unwrap();
        }
        path_backtrace.reverse();
        return path_backtrace;
    }

    fn dist(map: &HashMap<i32, GridPoint>, path: &Vec<i32>) -> (i32, i32) {
        let mut answer: (i32, i32) = (0, 0);
        for (index, point) in path[1..].iter().enumerate() {
            let start: &GridPoint = map.get(path.get(index).unwrap()).unwrap();
            match start.connections.get(point).unwrap() {
                DIRECTION::NORTH => answer.1 -= 1,
                DIRECTION::SOUTH => answer.1 += 1,
                DIRECTION::EAST => answer.0 += 1,
                DIRECTION::WEST => answer.0 -= 1,
                _ => ()
            }
        }
        return answer;
    }

    fn day_six_part_two() {
        let input: String = read_file("dataSrc/daySix.txt");

        let mut map: HashMap<i32, GridPoint> = HashMap::new();
        for line in input.split("\n") {
            let parts: Vec<&str> = line.split("-").collect();
            let base: i32 = parts.get(0).unwrap().parse().unwrap();
            let point: GridPoint = GridPoint { id: base, connections: HashMap::new() };
            map.insert(base, point);
            for connection in parts.get(1).unwrap().split(",") {
                if !map.contains_key(&connection.parse::<i32>().unwrap()) {
                    let new_point: GridPoint = GridPoint { id: connection.parse().unwrap(), connections: HashMap::new() };
                    map.insert(connection.parse().unwrap(), new_point);
                }
            }
        }
        for line in input.split("\n") {
            let parts: Vec<&str> = line.split("-").collect();
            let base: i32 = parts.get(0).unwrap().parse().unwrap();
            let mut point: GridPoint = map.get(&base).unwrap().clone();
            for connection in parts.get(1).unwrap().split(",") {
                let connection_id: i32 = connection.parse().unwrap();
                let mut connections_map = point.connections.clone();
                connections_map.insert(connection_id, DIRECTION::UNKNOWN);
                point.connections = connections_map;
                let mut other_point: GridPoint = map.get(&connection_id).unwrap().clone();
                connections_map = other_point.connections.clone();
                connections_map.insert(point.id, DIRECTION::UNKNOWN);
                other_point.connections = connections_map;
                map.insert(connection_id, other_point);
            }
            map.insert(base, point);
        }

        let mut ordered_map: Vec<&GridPoint> = map.iter().map(|x| x.1).collect();
        ordered_map.sort_by(|a, b| a.connections.len().cmp(&b.connections.len()));

        let mut north_edge: Vec<i32> = path(&map, ordered_map.get(0).unwrap(), ordered_map.get(1).unwrap());
        let mut west_edge: Vec<i32> = path(&map, ordered_map.get(0).unwrap(), ordered_map.get(2).unwrap());
        let mut extra_edge: Vec<i32> = path(&map, ordered_map.get(0).unwrap(), ordered_map.get(3).unwrap());
        if extra_edge.len() < north_edge.len() {
            north_edge = extra_edge;
        } else if extra_edge.len() < west_edge.len() {
            west_edge = extra_edge;
        }

        extra_edge = Vec::new();

        for _line in west_edge.iter() {
            for (index, node) in north_edge.iter().enumerate() {
                let mut point: GridPoint = map.get(node).unwrap().clone();
                let mut connections_map: HashMap<i32, DIRECTION> = point.connections.clone();
                if index < north_edge.len()-1 { 
                    connections_map.insert(north_edge[index+1], DIRECTION::EAST);
                }
                if index > 0 {
                    connections_map.insert(north_edge[index-1], DIRECTION::WEST);
                }
                let mut new_connections: HashMap<i32, DIRECTION> = HashMap::new();
                for connection in connections_map.iter() {
                    if *connection.1 == DIRECTION::UNKNOWN {
                        if extra_edge.contains(connection.0) {
                            new_connections.insert(*connection.0, DIRECTION::NORTH);
                        } else {
                            new_connections.insert(*connection.0, DIRECTION::SOUTH);
                        }
                    }
                }
                for connection in new_connections.iter() {
                    connections_map.insert(*connection.0,*connection.1);
                }
                point.connections = connections_map;
                map.insert(point.id, point);
            }
            extra_edge = north_edge.clone();
            let mut new_edge: Vec<i32> = Vec::new();
            for point in north_edge.iter() {
                for connection in map.get(point).unwrap().connections.iter() {
                    if *connection.1 == DIRECTION::SOUTH {
                        new_edge.push(*connection.0);
                        break;
                    }
                }
            }
            north_edge = new_edge;
        }

        let initial_path_ab: Vec<i32> = path(&map, map.get(&1).unwrap(), map.get(&2).unwrap());
        let initial_path_bc: Vec<i32> = path(&map, map.get(&2).unwrap(), map.get(&3).unwrap());
        let solution_path: Vec<i32> = path(&map, map.get(&1).unwrap(), map.get(&2026).unwrap());

        let initial_coords: ((i32, i32), (i32, i32), (i32, i32)) = ((47, 30), (29, 59), (56, 35));
        let true_ab_base_dist: (i32, i32) = (initial_coords.1.0 - initial_coords.0.0, initial_coords.1.1 - initial_coords.0.1);
        let true_bc_base_dist: (i32, i32) = (initial_coords.2.0 - initial_coords.1.0, initial_coords.2.1 - initial_coords.1.1);
        let base_dist_ab: (i32, i32) = dist(&map, &initial_path_ab);
        let base_dist_bc: (i32, i32) = dist(&map, &initial_path_bc);
        let solution_dist: (i32, i32) = dist(&map, &solution_path);

        let cob_matrix: Matrix2<f32> = Matrix2::from_vec(vec![base_dist_ab.0 as f32, base_dist_ab.1 as f32, base_dist_bc.0 as f32, base_dist_bc.1 as f32]).try_inverse().unwrap();
        
        let abbc_dist = cob_matrix * Vector2::from_vec(vec![solution_dist.0 as f32, solution_dist.1 as f32]);
        
        let sum =  (true_ab_base_dist.0 as f32 * abbc_dist.get(0).unwrap() + true_bc_base_dist.0 as f32 * abbc_dist.get(1).unwrap(), 
        true_ab_base_dist.1 as f32 * abbc_dist.get(0).unwrap() + true_bc_base_dist.1 as f32 * abbc_dist.get(1).unwrap());

        let solution: (f32, f32) = (initial_coords.0.0 as f32 + sum.0, initial_coords.0.1 as f32 + sum.1);
        println!("{:?}", solution);
    }
}