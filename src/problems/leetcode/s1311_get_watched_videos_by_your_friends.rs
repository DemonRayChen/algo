//! # 1311. Get Watched Videos by Your Friends
//! 来源: LeetCode | 链接: https://leetcode.com/problems/get-watched-videos-by-your-friends/description/
//! 难度: Medium ｜ 标签: BFS
//! 归属: Quest · BFS - Q2 | Date: 2026-12-28

pub struct Solution;

impl Solution {
    pub fn watched_videos_by_friends(
        watched_videos: Vec<Vec<String>>,
        friends: Vec<Vec<i32>>,
        id: i32,
        level: i32,
    ) -> Vec<String> {
        use std::collections::{HashMap, VecDeque};
        let id = id as usize;

        let mut count: HashMap<String, usize> = HashMap::new();
        let mut visited = vec![false; friends.len()];
        let mut queue = VecDeque::new();

        visited[id] = true;
        queue.push_back((id, 0));

        while let Some((i, l)) = queue.pop_front() {
            if l == level {
                for v in &watched_videos[i] {
                    *count.entry(v.clone()).or_insert(0) += 1;
                }
            } else {
                for &next_i in &friends[i] {
                    if visited[next_i as usize] {
                        continue;
                    }
                    queue.push_back((next_i as usize, l + 1));
                    visited[next_i as usize] = true;
                }
            }
        }

        let mut result: Vec<(usize, String)> =
            count.into_iter().map(|(name, cnt)| (cnt, name)).collect();
        result.sort();

        result.into_iter().map(|(_, name)| name).collect()
    }
}
