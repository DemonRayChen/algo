//! # 0215. Kth Largest Element in an Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/kth-largest-element-in-an-array/description/
//! 难度: Medium ｜ 标签: Array, Binary Search, Ternary Search
//! 归属: Quest · Sorting - Q3 | Date: 2026-12-09

pub struct Solution;

impl Solution {
    pub fn find_kth_largest(nums: Vec<i32>, k: i32) -> i32 {
        // use std::{cmp::Reverse, collections::BinaryHeap};
        // let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::with_capacity(k as usize);
        // for &num in &nums {
        //     if min_heap.len() < k as usize {
        //         min_heap.push(Reverse(num));
        //     } else {
        //         if let Some(Reverse(top)) = min_heap.peek() {
        //             if top < &num {
        //                 min_heap.pop();
        //                 min_heap.push(Reverse(num));
        //             }
        //         }
        //     }
        // }
        // min_heap.pop().unwrap().0

        // rust 内置方法
        // let n = nums.len();
        // let mut nums = nums;
        // *nums.select_nth_unstable(n - k as usize).1

        // quickselect
        let mut nums = nums;
        let target = k - 1;
        let mut lo = 0_usize;
        let mut hi = nums.len() - 1;

        fn median_of_three(a: i32, b: i32, c: i32) -> i32 {
            if a < b {
                if b < c {
                    b
                } else if a < c {
                    c
                } else {
                    a
                }
            } else {
                if a < c {
                    a
                } else if b < c {
                    c
                } else {
                    b
                }
            }
        }

        loop {
            if lo == hi {
                return nums[lo];
            }

            // 三数取中: 确定 pivot 值
            let mid = lo + (hi - lo) / 2;
            let pivot = median_of_three(nums[lo], nums[mid], nums[hi]);

            let (mut lt, mut i, mut gt) = (lo, lo, hi);
            while i <= gt {
                if nums[i] > pivot {
                    nums.swap(lt, i);
                    lt += 1;
                    i += 1;
                } else if nums[i] < pivot {
                    nums.swap(i, gt);
                    gt -= 1;
                } else {
                    i += 1;
                }
            }
            if (target as usize) < lt {
                hi = lt - 1;
            } else if target as usize > gt {
                lo = gt + 1;
            } else {
                return pivot;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::find_kth_largest(vec![3, 2, 1, 5, 6, 4], 2), 5);
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::find_kth_largest(vec![3, 2, 3, 1, 2, 4, 5, 5, 6], 4),
            4
        );
    }
}
