use crate::Args;
use std::io;
use std::collections::HashMap;

pub fn puzzle(data: &[&str], args: &Args) -> Result<String, io::Error> {
    let journey: Vec<u32> = data[0].chars().filter_map(|s| 
        match s {
            'r' => Some(0),
            'o' => Some(1),
            'y' => Some(2),
            'g' => Some(3),
            'b' => Some(4),
            'v' => Some(5),
            _ => None
        })
        .collect();

    let mut sixes = 0;
    let mut offset = 0;
    if args.part_two {
        let mut reorder = HashMap::new();
        for item in journey {
            *reorder.entry(item).or_default() += 1;
        }
        let mut new_offset = offset;
        let mut done: bool = false;
        loop {
            while !done && *reorder.get(&new_offset).unwrap_or(&0) == 0 {
                new_offset = (new_offset + 5) % 6;
                if new_offset == offset {
                    done = true;
                }
            }
            if !done {
                sixes += *reorder.get(&new_offset).unwrap_or(&0);
                if new_offset > offset {
                    sixes -= 1;
                }
                offset = new_offset;
                *reorder.entry(new_offset).or_default() = 0;
            }
            if done {
                break;
            }
        } 
    }
    else {
        for c in journey.iter() {
            if *c <= offset {
                sixes += 1;
            }
            offset = *c;
        }
    }
    let total: u32 = sixes * 6 + offset;

    Ok(format!("Total: {total}"))
}
