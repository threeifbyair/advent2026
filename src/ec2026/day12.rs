use crate::util::grid::Grid;
use crate::util::grid::Coord;
use crate::util::grid::Direction;
use crate::util::indent::IndentExt;
use crate::Args;
use std::io;
use std::collections::HashSet;

fn _recursive_least_spells(grid: &mut Grid<char>, position: usize, depth: usize, verbose: bool) -> usize {
    let (x, y) = grid.get_size();
    let mut single_shots: usize = 0;
    let mut position = position;
    let mut do_horizontal = false;
    let mut do_vertical = false;
    while position < x * y {
        let local = grid.get((position % x, position / x));
        let neighbors = grid.get_neighbors((position % x, position / x));

        //println!("ZZZ x {} y {} local {} neighbors {:?}", position % x, position / x, local, neighbors);

        // Conditions for single-shot.
        if *local == '#' && 
            (*neighbors[1] == '.' || *neighbors[1] == '|') && 
            (*neighbors[3] == '.' || *neighbors[3] == '-') &&
            (*neighbors[4] == '.' || *neighbors[4] == '-') &&
            (*neighbors[6] == '.' || *neighbors[6] == '|') {
            //let local = grid.get_mut((position % x, position / x));
            //*local = 'X';
            single_shots += 1;
            position += 1;
            continue;
        } 

        do_horizontal = *local == '#' && *neighbors[1] == '.';
        do_vertical = *local == '#' && *neighbors[3] == '.';

        if do_horizontal || do_vertical {
            break;
        }

        position += 1;
    }
    if position == x * y {
        // No more to find!
        return single_shots;
    }

    // We should restore at the end.
    let testing_grid = grid.clone();

    // OK. At this point we have to throw a spell. So we throw a horizontal spell and a vertical spell and see what works best.
    let this_coord = Coord::new((position % x) as isize, (position / x) as isize);
    if verbose {
        println!("\n{:>width$}Entering depth {depth} coord {this_coord:?} singles {single_shots}, horizontal {do_horizontal}, vertical {do_vertical}, grid:", "", width = depth*2);
        println!("{}", grid.indented(depth*2));
    }

    // First the horizontal version.
    let horizontal = if do_horizontal {
        let mut old_row_right: Vec<char> = Vec::new();
        for i in this_coord.x..x as isize {
            let row_entry = grid.get_mut((i as isize, this_coord.y as isize));
            if *row_entry == '.' {
                break;
            }
            old_row_right.push(*row_entry);
            *row_entry = '-';
        }
        //println!("{:>width$}ZZZ horizontal recursion", "", width = depth * 2);
        let result = recursive_least_spells(grid, position + 1, depth + 1, verbose);
        //println!("{:>width$}ZZZ end horizontal recursion, result {result}", "", width = depth * 2);
        for (i, e) in old_row_right.iter().enumerate() {
            let row_entry = grid.get_mut((this_coord.x + i as isize, this_coord.y as isize));
            *row_entry = *e;
        }
        result
    }
    else {
        usize::MAX
    };
    // And now the vertical version.
    let vertical = if do_vertical {
        let mut old_col_down: Vec<char> = Vec::new();
        for i in this_coord.y..y as isize {
            let col_entry = grid.get_mut((this_coord.x as isize, i as isize));
            if *col_entry == '.' {
                break;
            }
            old_col_down.push(*col_entry);
            *col_entry = '|';
        }
        //println!("{:>width$}ZZZ vertical recursion", "", width = depth * 2);
        let result = recursive_least_spells(grid, position + 1, depth + 1, verbose);
        //println!("{:>width$}ZZZ end vertical recursion, result {result}", "", width = depth * 2);
        for (i, e) in old_col_down.iter().enumerate() {
            let col_entry = grid.get_mut((this_coord.x as isize, this_coord.y + i as isize));
            *col_entry = *e;
        }
        result
    }
    else {
        usize::MAX
    };
    if verbose {
        println!("\n{:>width$}Leaving depth {depth} coord {this_coord:?} singles {single_shots}, result {result}, grid:", "", width = depth*2, result = single_shots + 1 + if horizontal < vertical { horizontal } else { vertical });
        println!("{}", grid.indented(depth*2));
    }



    assert_eq!(*grid, testing_grid);

    single_shots + 1 + if horizontal < vertical { horizontal } else { vertical }

}

fn trace_shape(grid: &Grid<char>, orig_x: usize, orig_y: usize, _verbose: bool) -> Vec<(usize, Direction)> {
    // We assume that we start at a top-left corner. Note that this might not be THE top-left corner.
    assert_eq!(*grid.get((orig_x, orig_y)), '#');
    let first_neighbors = grid.get_neighbors((orig_x, orig_y));
    assert_eq!(*first_neighbors[1], '.');
    assert_eq!(*first_neighbors[3], '.');
    assert_eq!(*first_neighbors[4], '#');
    assert_eq!(*first_neighbors[6], '#');
    let mut x = orig_x;
    let mut y = orig_y;
    let mut result: Vec<(usize, Direction)> = Vec::new();
    let mut direction: Direction = Direction::East;
    let mut check_less: bool = true;  // should we be looking at the top to change or the bottom? (equally left/right)


    let mut x_length: usize = 0;
    let mut direction: Direction = Direction::North;
    let (x_size, y_size) = grid.get_size();
    for right_x in x..x_size {
        let neighbors = grid.get_neighbors((right_x,y));
        if *grid.get_neighbors((right_x, y))[4] == '.' {
            break;
        }
        x_length += 1;
    }

    (x_length, direction)
}


fn knock_out_squares(grid: &mut Grid<char>, verbose: bool) -> usize {
    // Go through the grid, looking for the top left corner of a square. 
    // For each square, take the lower of its width or height.
    let mut least_spells: usize = 0;
    let (x_size, y_size) = grid.get_size();
    let mut corners_seen: HashSet<(usize, usize)> = HashSet::new();

    for x in 0..x_size {
        for y in 0..y_size {
            let value = grid.get((x,y));
            let neighbors = grid.get_neighbors((x,y));
            if *value == '#' && *neighbors[1] == '.' && *neighbors[3] == '.' {
                if verbose {
                    println!("Found top left at ({x}, {y})")
                }
                // This is the top left corner.
                if corners_seen.contains(&(x,y)) {
                    // But it's a top left we've already seen.
                    continue;
                }
                corners_seen.insert((x,y));

                // Now trace the shape.
                let mut x_length: usize = 0;
                for right_x in x..x_size {
                    if *grid.get_neighbots((right_x, y))[4] == '.' {
                        break;
                    }
                    x_length += 1;
                }







                let mut x_length: usize = 1;
                for right_x in (x + 1)..x_size {
                    if *grid.get((right_x, y)) == '.' {
                        break;
                    }
                    x_length += 1;
                }
                let mut y_length: usize = 1;
                for bottom_y in (y + 1)..y_size {
                    if *grid.get((x, bottom_y)) == '.' {
                        break;
                    }
                    y_length += 1;
                }
                if verbose {
                    println!("Found top left at ({x}, {y}) size ({x_length}, {y_length}) requiring {} spells", if y_length < x_length { y_length } else { x_length });
                }
                least_spells += if y_length < x_length { y_length } else { x_length };
            }
        }
    }

    least_spells
}

pub fn puzzle(data: &[&str], args: &Args) -> Result<String, io::Error> {
    let grid: Grid<char> = Grid::new(data, '.');
    let mut cloned_grid = grid.clone();
    let least_spells = knock_out_squares(&mut cloned_grid, args.verbose);
    Ok(format!("Least: {least_spells}"))
}
