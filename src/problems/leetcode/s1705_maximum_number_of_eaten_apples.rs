//! # 0686. Repeated String Match
//! 来源: LeetCode | 链接: https://leetcode.com/problems/repeated-string-match/description/
//! 难度: Medium ｜ 标签: String, String Matching, Z Algorithm, Knuth-Morris-Pratt Algorithm,
//! Boyer-Moore String-Search Algorithm
//! 归属: Quest · Sequence Valley - Assignment - i | Date: 2026-12-01

pub struct Solution;

impl Solution {
    pub fn eaten_apples(apples: Vec<i32>, days: Vec<i32>) -> i32 {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;

        let n = apples.len();
        let mut heap: BinaryHeap<(Reverse<usize>, i32)> = BinaryHeap::new();
        let mut day = 0;
        let mut eaten = 0;

        loop {
            if day < n && apples[day] > 0 {
                heap.push((Reverse(day + days[day] as usize), apples[day]));
            }

            while let Some(&(Reverse(deadline), _)) = heap.peek() {
                if deadline <= day {
                    heap.pop();
                } else {
                    break;
                }
            }

            if let Some((Reverse(deadline), mut cnt)) = heap.pop() {
                eaten += 1;
                cnt -= 1;
                if cnt > 0 {
                    heap.push((Reverse(deadline), cnt));
                }
            }

            day += 1;

            if day >= n && heap.is_empty() {
                break;
            }
        }

        eaten
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::eaten_apples(vec![1, 2, 3, 5, 2], vec![3, 2, 1, 4, 2]),
            7
        );
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::eaten_apples(vec![3, 0, 0, 0, 0, 2], vec![3, 0, 0, 0, 0, 2]),
            5
        );
    }
}
