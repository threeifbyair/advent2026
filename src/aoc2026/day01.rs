use crate::Args;
use std::io;
use std::collections::HashMap;

pub fn puzzle(data: &[&str], args: &Args) -> Result<String, io::Error> {
    let frequencies: Vec<u32> = data.iter().filter_map(|s| s.parse().ok()).collect();

    let mut counts = HashMap::new();
    for item in frequencies {
        *counts.entry(item).or_default() += 1;
    }
    let mut freq_vector: Vec<(u32, u32)> = counts.into_iter().collect();
    freq_vector.sort_unstable_by(|a, b| {
        if args.part_two {
            a.1.cmp(&b.1)
        } else {
            b.1.cmp(&a.1)
        }
    });
    
    let total: u32 = freq_vector[0].0 * freq_vector[1].0 * freq_vector[2].0;

    Ok(format!("Total: {total}"))
}
