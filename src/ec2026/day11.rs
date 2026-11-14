use crate::Args;
use std::io;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct PortalRing {
    num_portals: usize,
    destinations: HashMap<usize, HashSet<usize>>,
}

impl PortalRing {
    pub fn new(data: &[&str]) -> Self {
        let mut lines = data.into_iter();
        let first_line = lines.next().unwrap();
        let num_portals: usize = (*first_line).split_once(": ").unwrap().1.parse::<usize>().unwrap();
        let _blank_line = lines.next();
        let mut destinations: HashMap<usize, HashSet<usize>> = HashMap::new();
        // Now fill in the neighbors.
        for offset in 0..num_portals as isize {
            let mut dests: HashSet<usize> = HashSet::new();
            dests.insert((offset - 1).rem_euclid(num_portals as isize) as usize);
            dests.insert((offset + 1).rem_euclid(num_portals as isize) as usize);
            destinations.insert(offset as usize, dests);
        }
        for shortcut in lines {
            let shortcut_vec: Vec<usize> = (*shortcut).split(' ').map(|v| v.parse().unwrap()).collect();
            assert_eq!(shortcut_vec.len(), 2);
            println!("Shortcut vector: {shortcut_vec:?}");
            for choice in 0usize..2usize {
                let this_portal = destinations.get_mut(&shortcut_vec[choice].rem_euclid(num_portals)).unwrap();
                this_portal.insert(shortcut_vec[1usize - choice].rem_euclid(num_portals));
            }
        }

        PortalRing { num_portals, destinations }
    }

    pub fn calc_initial_strain(&self) -> usize {
        let half_size = (self.num_portals - 1) / 2;
        let combinations = (half_size * (half_size + 1)) / 2;
        let per_entry = combinations * 2 + if self.num_portals % 2 == 0 { self.num_portals / 2 } else { 0 };
        per_entry * self.num_portals
    }

    pub fn calc_strain_breadthfirst_from(&self, start: usize, verbose: bool) -> usize {
        let mut distance: HashSet<usize> = HashSet::new();
        let mut final_distance: HashMap<usize, usize> = HashMap::new();
        let mut cur_distance: usize = 0;
        distance.insert(start);
        final_distance.insert(start, cur_distance);
        while distance.len() > 0 && final_distance.keys().len() < self.num_portals && cur_distance < self.num_portals {
            cur_distance += 1;
            let mut next_distance: HashSet<usize> = HashSet::new();
            for startpoint in distance.into_iter() {
                assert!(final_distance.contains_key(&startpoint));
                for dest in &self.destinations[&startpoint] {
                    if !final_distance.contains_key(&dest) {
                        // This is somewhere we haven't seen before.
                        final_distance.insert(*dest, cur_distance);
                        next_distance.insert(*dest);
                    }
                }
            }
            distance = next_distance;
        }
        if verbose {
            println!("Strain from {start}:\n{:#?}", final_distance);
        }
        final_distance.values().sum()
    }

    pub fn calc_strain_breadthfirst(&self, verbose: bool) -> usize {
        (0..self.num_portals).map(|n| self.calc_strain_breadthfirst_from(n, verbose)).sum()
    }
}


impl std::fmt::Display for PortalRing
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Portals: {}", self.num_portals)?;
        let mut destinations = self.destinations.keys().copied().collect::<Vec<usize>>();
        destinations.sort_unstable();
        for destination in destinations {
            writeln!(f, "Destinations from {destination}: {:?}", self.destinations[&destination])?;
        }
        Ok(())
    }
}

pub fn puzzle(data: &[&str], args: &Args) -> Result<String, io::Error> {
    let portal_ring = PortalRing::new(data);
    let initial_strain = portal_ring.calc_initial_strain();

    if args.verbose {
        println!("Portal ring:\n{portal_ring}");
        println!("Initial strain: {initial_strain}");
    }

    let final_strain = portal_ring.calc_strain_breadthfirst(args.verbose);
    if args.verbose {
        println!("Final strain: {final_strain}");
    }

    Ok(format!("Resonance: {}", initial_strain - final_strain))
}
