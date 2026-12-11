use crate::util::grid::Grid;
use crate::util::grid::Coord;
use crate::Args;
use std::io;
use std::collections::HashSet;

pub fn puzzle(data: &[&str], args: &Args) -> Result<String, io::Error> {
    let grid: Grid<char> = Grid::new(data, '.');

    if args.verbose {
        println!("Initial grid:\n{grid:?}");
    }

    let total_squares = if args.part_two {
        let mut total_squares: u32 = 0;
        let grid_size = grid.get_size();
        // Despite constructing the grid, we're going to deconstruct it.
        let mut tree_vec: Vec<Coord> = Vec::new();
        let mut tree_set: HashSet<Coord> = HashSet::new();
        for y in 0..grid_size.1 {
            for x in 0..grid_size.0 {
                if *grid.get((x,y)) == '#' {
                    tree_vec.push(Coord{x:x as isize,y:y as isize});
                    tree_set.insert(Coord{x:x as isize,y:y as isize});
                }
            }
        }
        if args.verbose {
            println!("Tree vector: {tree_vec:?}");
        }
        for first_offset in 0..tree_vec.len() {
            for second_offset in (first_offset+1)..tree_vec.len() {
                let first_tree = tree_vec[first_offset];
                let second_tree = tree_vec[second_offset];
                let positive = second_tree.x >= first_tree.x;
                let dx = if positive {second_tree.x - first_tree.x} else {first_tree.x - second_tree.x};
                let dy = if positive {second_tree.y - first_tree.y} else {first_tree.y - second_tree.y};
                let tree_offset_1 = first_tree.y as usize * grid_size.0 + first_tree.x as usize;
                let tree_offset_2 = second_tree.y as usize * grid_size.0 + second_tree.x as usize;
                let third_tree = Coord { x: first_tree.x - dy, y: first_tree.y + dx};
                let fourth_tree = Coord { x: second_tree.x - dy, y: second_tree.y + dx};
                //if args.verbose {
                //    println!("Found {first_tree:?} and {second_tree:?}, offset ({dx},{dy}), looking at {third_tree:?} and {fourth_tree:?}");
                //}
                if third_tree.x < 0 || third_tree.x as usize >= grid_size.0 || third_tree.y < 0 || third_tree.y as usize >= grid_size.1 {
                    continue;
                }
                let tree_offset_3 = third_tree.y as usize * grid_size.0 + third_tree.x as usize;
                if tree_offset_3 <= tree_offset_2 {
                    continue;
                }
                if fourth_tree.x < 0 || fourth_tree.x as usize >= grid_size.0 || fourth_tree.y < 0 || fourth_tree.y as usize >= grid_size.1 {
                    continue;
                }
                let tree_offset_4 = fourth_tree.y as usize * grid_size.0 + fourth_tree.x as usize;
                if tree_offset_4 <= tree_offset_2 {
                    continue;
                }
                // OK, these are real places on the grid.
                if tree_set.contains(&third_tree) && tree_set.contains(&fourth_tree) {
                    if args.verbose {
                        println!("Found a square at {first_tree:?} -> {second_tree:?} -> {third_tree:?} -> {fourth_tree:?}");
                        println!("Offsets {tree_offset_1} -> {tree_offset_2} -> {tree_offset_3} -> {tree_offset_4}");
                    }
                    total_squares += 1;
                }
            }
        }
        total_squares
    }
    else {
        let mut total_squares: u32 = 0;
        let grid_size = grid.get_size();
        for x in 0..grid_size.0 {
            for y in 0..grid_size.1 {
                if *grid.get((x,y)) == '#' {
                    for x2 in (x+1)..grid_size.0 {
                        // Let's find some matching pounds.
                        if *grid.get((x2,y)) == '#' {
                            let y2 = y + (x2 - x);
                            if y2 < grid_size.1 {
                                if *grid.get((x,y2)) == '#' && *grid.get((x2,y2)) == '#' {
                                    if args.verbose {
                                        println!("Found a square at ({x},{y}) -> ({x2},{y2})");
                                    } 
                                    total_squares += 1;
                                }
                            }
                        }
                    }
                }
            }
        }


        total_squares
    };

    Ok(format!("Total squares: {}", total_squares))
}
