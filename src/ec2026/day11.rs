use crate::Args;
use std::io;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct PortalRing {
    num_portals: usize,
    destinations: HashMap<usize, HashSet<usize>>,
    initial_strain: usize,
    final_strain: usize,
}

impl PortalRing {
    pub fn new(data: &[&str], part_two: bool, verbose: bool) -> Self {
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
            if part_two {
                dests.insert((offset - 2).rem_euclid(num_portals as isize) as usize);
                dests.insert((offset + 2).rem_euclid(num_portals as isize) as usize);
                dests.insert((offset - 3).rem_euclid(num_portals as isize) as usize);
                dests.insert((offset + 3).rem_euclid(num_portals as isize) as usize);
            }
            destinations.insert(offset as usize, dests);
        }
        let first_ring = PortalRing { num_portals, destinations: destinations.clone(), initial_strain: 0, final_strain: 0 };
        let initial_strain = first_ring.calc_strain_breadthfirst(verbose);
        let first_ring: PortalRing = PortalRing { num_portals, destinations: first_ring.destinations, initial_strain, final_strain: 0 };
        if verbose {
            println!("Initial portal ring:\n{first_ring}");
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
        let prefinal_ring: PortalRing = PortalRing { num_portals, destinations, initial_strain: first_ring.initial_strain, final_strain: 0 };
        let final_strain = prefinal_ring.calc_strain_breadthfirst(verbose);

        PortalRing { num_portals, destinations: prefinal_ring.destinations, initial_strain: prefinal_ring.initial_strain, final_strain }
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
        writeln!(f, "Portals: {}, initial strain: {}, final strain: {}", self.num_portals, self.initial_strain, self.final_strain)?;
        let mut destinations = self.destinations.keys().copied().collect::<Vec<usize>>();
        destinations.sort_unstable();
        for destination in destinations {
            writeln!(f, "Destinations from {destination}: {:?}", self.destinations[&destination])?;
        }
        Ok(())
    }
}

fn try_shortcuts(cloned_ring: &mut PortalRing, shortcuts: Vec<(usize, usize)>, verbose: bool) -> usize {
    
    for shortcut in &shortcuts {
        if cloned_ring.destinations[&shortcut.0].contains(&shortcut.1) {
            return usize::MAX;
        }

    }
    if verbose {
        println!("Trying shortcuts: {shortcuts:?}");
    }

    for shortcut in &shortcuts {
        let start_portal = cloned_ring.destinations.get_mut(&shortcut.0).unwrap();
        start_portal.insert(shortcut.1);
        let end_portal = cloned_ring.destinations.get_mut(&shortcut.1).unwrap();
        end_portal.insert(shortcut.0);

    }

    let strain = cloned_ring.calc_strain_breadthfirst(verbose);
    for shortcut in &shortcuts {
        let start_portal = cloned_ring.destinations.get_mut(&shortcut.0).unwrap();
        start_portal.remove(&shortcut.1);
        let end_portal = cloned_ring.destinations.get_mut(&shortcut.1).unwrap();
        end_portal.remove(&shortcut.0);

    }

    strain
}

pub fn puzzle(data: &[&str], args: &Args) -> Result<String, io::Error> {
    let portal_ring = PortalRing::new(data, args.part_two || args.part_three, args.verbose);
    if args.verbose {
        println!("Final portal ring:\n{portal_ring}");
    }

    let initial_strain = portal_ring.initial_strain;
    let final_strain = portal_ring.final_strain;

    if args.part_three {
        assert_eq!(portal_ring.num_portals % 8, 0); 
        let num_placements = portal_ring.num_portals / 8;
        let mut cloned_ring = portal_ring.clone();
        let mut final_strain = final_strain;
        let mut links_used: HashSet<usize> = HashSet::new();
        println!("Starting to find links...");
        for link1s in (0..cloned_ring.num_portals).step_by(num_placements) {
            links_used.insert(link1s);
            for link2s in (link1s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                if links_used.contains(&link2s) {
                    continue;
                }
                links_used.insert(link2s);
                for link3s in (link2s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                    if links_used.contains(&link3s) {
                        continue;
                    }
                    links_used.insert(link3s);
                    for link4s in (link3s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                        if links_used.contains(&link4s) {
                            continue;
                        }
                        links_used.insert(link4s);
                        for link1e in (link1s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                            if links_used.contains(&link1e) {
                                continue;
                            }
                            links_used.insert(link1e);
                            for link2e in (link2s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                                if links_used.contains(&link2e) {
                                    continue;
                                }
                                links_used.insert(link2e);
                                for link3e in (link3s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                                    if links_used.contains(&link3e) {
                                        continue;
                                    }
                                    links_used.insert(link3e);
                                    for link4e in (link4s + num_placements..cloned_ring.num_portals).step_by(num_placements) {
                                        if links_used.contains(&link4e) {
                                            continue;
                                        }
                                        links_used.insert(link4e);
                                        for placement in 0..num_placements {
                                            let shortcuts: Vec<(usize, usize)> = vec![(link1s+placement, link1e+placement),
                                                (link2s+placement, link2e+placement),
                                                (link3s+placement, link3e+placement),
                                                (link4s+placement, link4e+placement),
                                            ];
                                            let strain = try_shortcuts(&mut cloned_ring, shortcuts, args.verbose);
                                            if strain < final_strain {
                                                final_strain = strain;
                                            }

                                        }
                                        links_used.remove(&link4e);
                                    }
                                    links_used.remove(&link3e);
                                }
                                links_used.remove(&link2e);
                            }
                            links_used.remove(&link1e);
                        }
                        links_used.remove(&link4s);
                    }
                    links_used.remove(&link3s);
                }
                links_used.remove(&link2s);
            }
            links_used.remove(&link1s);

        }
        println!("Links done.");



        Ok(format!("Resonance: {}", initial_strain - final_strain))
    }
    else if args.part_two {
        // We have to look at adding a connection and seeing if it will improve things. 
        let mut final_strain = final_strain;
        let mut cloned_ring = portal_ring.clone();

        for start in 0..cloned_ring.num_portals-1 {
            for end in start+1..cloned_ring.num_portals {
                let shortcut: Vec<(usize, usize)> = vec![(start, end)];
                let strain = try_shortcuts(&mut cloned_ring, shortcut, args.verbose);
                if final_strain > strain {
                    final_strain = strain;
                }
            }
        }

        Ok(format!("Resonance: {}", initial_strain - final_strain))
    }
    else {
        Ok(format!("Resonance: {}", initial_strain - final_strain))
    }
}
