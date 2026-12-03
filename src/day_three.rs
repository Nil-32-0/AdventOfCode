pub mod daythree {
    use std::ops::RangeFrom;
    use crate::read_file::read_file;
    use ndarray::{Array, arr2};

    pub fn day_three(part_two: &String) {
        if part_two != "Y" {
            day_three_part_one();
        } else {
            day_three_part_two();
        }
    }

    fn day_three_part_one() {
        let input = read_file("dataSrc/dayThree.txt");

        let grid: Vec<Vec<char>> = input.split("\n").map(|x| x.chars().collect()).collect();

        let mut count: i32 = 0;
        for (yindex, val) in grid.iter().enumerate() {
            for pair in scan_row(val) {
                let dist: usize = pair.1 - pair.0;
                if yindex + dist < grid.len() && square_exists(&grid, pair.0, yindex, dist){
                    count += 1;
                }
            }
        }
        println!("Count: {count}");
    }

    fn scan_row(row: &Vec<char>) -> Vec<(usize, usize)> {
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        for (index, val) in row.iter().enumerate() {
            if *val == '#' && index < row.len() - 1 {
                for (index_two, val_two) in row[RangeFrom{start: index+1}].iter().enumerate() {
                    if *val_two == '#' {
                        pairs.push((index, index + index_two + 1));
                    }
                }
            }
        }
        return pairs;
    }

    fn square_exists(grid: &Vec<Vec<char>>, x_pos: usize, y_pos: usize, edge_len: usize) -> bool {
        return grid[y_pos][x_pos] == '#' &&
            grid[y_pos][x_pos + edge_len] == '#' &&
            grid[y_pos + edge_len][x_pos] == '#' &&
            grid[y_pos + edge_len][x_pos + edge_len] == '#';
    }

    fn day_three_part_two() {
        let input = read_file("dataSrc/dayThree.txt");

        let mut points: Vec<(isize, isize)> = Vec::new();
        let grid: Vec<Vec<char>> = input.split("\n").map(|x| x.chars().collect()).collect();

        for (yindex, val) in input.split("\n").enumerate() {
            for (xindex, chr) in val.chars().enumerate() {
                if chr == '#' {
                    points.push((xindex as isize, yindex as isize));
                }
            }
        }

        let mut count: i32 = 0;
        for (index, point) in points.iter().enumerate() {
            for second_point in points[RangeFrom{start: index+1}].iter() {
                if rot_square_exists(&grid, *point, *second_point) {
                    count += 1;
                }
            }
        }

        // Squares are counted exactly twice each
        count /= 2;
        println!("Count: {count}")
    }

    fn rot_square_exists(grid: &Vec<Vec<char>>, point_a: (isize, isize), point_b: (isize, isize)) -> bool {
        // Calculate dist from point a to b, then rotate 90 degrees clockwise
        let dist = Array::from(vec![point_b.0 - point_a.0, point_b.1 - point_a.1]);
        let rot_arr = arr2(&[[0, -1 as isize], [1, 0]]);
        
        let rot_dist = rot_arr.dot(&dist);

        let point_c = (point_a.0 + rot_dist[0], point_a.1 + rot_dist[1]);
        let point_d = (point_b.0 + rot_dist[0], point_b.1 + rot_dist[1]);
        if point_c.0 < 0 || point_c.1 < 0 || point_d.0 < 0 || point_d.1 < 0 {
            return false;
        }
        if point_c.0 as usize >= grid[0].len() || point_c.1 as usize >= grid.len() || point_d.0 as usize >= grid[0].len() || point_d.1 as usize >= grid.len() {
            return false;
        }
        return grid[point_c.1 as usize][point_c.0 as usize] == '#' && grid[point_d.1 as usize][point_d.0 as usize] == '#';
    }
}