//! # 0815. Bus Routes
//! 来源: LeetCode | 链接: https://leetcode.com/problems/bus-routes/description/
//! 难度: Hard ｜ 标签: BFS
//! 归属: Quest · BFS - Q4 | Date: 2026-12-29

use std::collections::{HashMap, HashSet, VecDeque};

pub struct Solution;

impl Solution {
    pub fn num_buses_to_destination(routes: Vec<Vec<i32>>, source: i32, target: i32) -> i32 {
        //         if source == target {
        //             return 0;
        //         }
        //         use std::collections::HashMap;
        //         let mut map: HashMap<i32, Vec<usize>> = HashMap::new();
        //         let mut source_bus = Vec::new();
        //         let mut target_bus = Vec::new();
        //         for (bus, route) in routes.iter().enumerate() {
        //             for &s in route {
        //                 map.entry(s).or_default().push(bus);
        //                 if s == source {
        //                     source_bus.push(bus);
        //                 }
        //                 if s == target {
        //                     target_bus.push(bus);
        //                 }
        //             }
        //         }
        //
        //         let mut graph = vec![Vec::new(); routes.len()];
        //         for (bus, route) in routes.iter().enumerate() {
        //             graph[bus] = route
        //                 .iter()
        //                 .filter_map(|k| map.get(k))
        //                 .flatten()
        //                 .collect::<HashSet<_>>()
        //                 .into_iter()
        //                 .copied()
        //                 .collect();
        //         }
        //
        //         let mut visited = vec![false; routes.len()];
        //         let mut queue: VecDeque<(usize, i32)> = VecDeque::new();
        //         for &t in &target_bus {
        //             queue.push_back((t, 1));
        //             visited[t] = true;
        //         }
        //
        //         let mut ans = i32::MAX;
        //
        //         while let Some((cur, cnt)) = queue.pop_front() {
        //             if map.get(&source).map_or(false, |v| v.contains(&cur)) {
        //                 ans = ans.min(cnt);
        //             }
        //
        //             for &next in &graph[cur] {
        //                 if visited[next] {
        //                     continue;
        //                 }
        //                 queue.push_back((next, cnt + 1));
        //                 visited[next] = true;
        //             }
        //         }
        //
        //         if ans == i32::MAX { -1 } else { ans }

        // 使用站点进行 BFS
        if source == target {
            return 0;
        }

        //
        let stop_to_buses: HashMap<i32, Vec<usize>> = {
            let mut m: HashMap<i32, Vec<usize>> = HashMap::new();
            for (bus, route) in routes.iter().enumerate() {
                for &stop in route {
                    m.entry(stop).or_default().push(bus);
                }
            }
            m
        };

        let mut visited_stop: HashSet<i32> = HashSet::new();
        let mut visited_bus: HashSet<usize> = HashSet::new();

        let mut queue: VecDeque<i32> = VecDeque::new();
        queue.push_back(source);

        visited_stop.insert(source);
        let mut buses = 0;

        while !queue.is_empty() {
            let size = queue.len();
            buses += 1;

            for _ in 0..size {
                let stop = queue.pop_front().unwrap();

                for &bus in stop_to_buses.get(&stop).into_iter().flatten() {
                    if visited_bus.contains(&bus) {
                        continue;
                    }
                    visited_bus.insert(bus);

                    for &next_stop in &routes[bus] {
                        if next_stop == target {
                            return buses;
                        }
                        if visited_stop.insert(next_stop) {
                            queue.push_back(next_stop);
                        }
                    }
                }
            }
        }

        -1
    }
}
