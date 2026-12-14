//! # 0436. Find Right Interval
//! 来源: LeetCode | 链接: https://leetcode.com/problems/find-right-interval/description/
//! 难度: Medium ｜ 标签: Array, Binary Search, Sorting
//! 归属: Quest · Sorting Quiz - Q2 | Date: 2026-12-14

pub struct Solution;
impl Solution {
    pub fn find_right_interval(intervals: Vec<Vec<i32>>) -> Vec<i32> {
        let n = intervals.len();

        let mut starts: Vec<(i32, usize)> = intervals
            .iter()
            .enumerate()
            .map(|(i, v)| (v[0], i))
            .collect();
        starts.sort_unstable_by_key(|&(s, _)| s);

        intervals
            .iter()
            .map(|v| {
                let j = starts.partition_point(|&(s, _)| s < v[1]);
                if j < n { starts[j].1 as i32 } else { -1 }
            })
            .collect()
    }
}
