//! # 0841. Keys and Rooms
//! 来源: LeetCode | 链接: https://leetcode.com/problems/keys-and-rooms/description/
//! 难度: Easy ｜ 标签: Graph, BFS
//! 归属: Quest · Graph Quiz - Q1 | Date: 2027-01-02

pub struct Solution;

impl Solution {
    pub fn can_visit_all_rooms(rooms: Vec<Vec<i32>>) -> bool {
        use std::collections::VecDeque;
        let n = rooms.len();
        let mut visited = vec![false; n];
        visited[0] = true;
        let mut queue = VecDeque::new();
        queue.push_back(0);
        while let Some(room) = queue.pop_front() {
            for &next in &rooms[room] {
                if visited[next as usize] {
                    continue;
                }
                queue.push_back(next as usize);
                visited[next as usize] = true;
            }
        }

        visited.iter().all(|&b| b)
    }
}
