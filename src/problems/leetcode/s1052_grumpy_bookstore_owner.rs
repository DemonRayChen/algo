//! # 1052. Grumpy Bookstore Owner
//! 来源: LeetCode | 链接: https://leetcode.com/problems/grumpy-bookstore-owner/description/
//! 难度: Medium ｜ 标签: Array, Sliding Window
//! 归属: Quest · Recursion Quiz1 - Q2 | Date: 2026-12-21

pub struct Solution;

impl Solution {
    pub fn max_satisfied(customers: Vec<i32>, grumpy: Vec<i32>, minutes: i32) -> i32 {
        let n = customers.len();
        let m = minutes as usize;

        // 1. 基础满意人数
        let base: i32 = (0..n)
            .filter(|&i| grumpy[i] == 0)
            .map(|i| customers[i])
            .sum();

        // 2. 滑动窗口找最大增量（只算 grumpy=1 的分钟）
        let mut extra = 0;
        let mut window = 0;
        for i in 0..n {
            // 窗口右端进入
            if grumpy[i] == 1 {
                window += customers[i];
            }
            // 窗口超出长度，左端滑出
            if i >= m && grumpy[i - m] == 1 {
                window -= customers[i - m];
            }
            extra = extra.max(window);
        }

        base + extra
    }
}
