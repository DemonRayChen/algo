//! # 0852. Peak Index in a Mountain Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/peak-index-in-a-mountain-array/description/
//! 难度: Medium ｜ 标签: Array, Binary Search, Ternary Search
//! 归属: Quest · Binary Search - Q1 | Date: 2026-12-08

pub struct Solution;

impl Solution {
    pub fn peak_index_in_a_mountain_array(arr: Vec<i32>) -> i32 {
        let mut l = 0_usize;
        let mut r = arr.len();

        loop {
            let mid = (l + r) / 2;
            if arr[mid] >= arr[mid - 1] && arr[mid] >= arr[mid + 1] {
                return mid as i32;
            } else if arr[mid - 1] < arr[mid] {
                l = mid;
            } else {
                r = mid;
            }
            if l == r {
                break;
            }
        }
        l as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::peak_index_in_a_mountain_array(vec![0, 1, 0]), 1);
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::peak_index_in_a_mountain_array(vec![0, 2, 1, 0]),
            1
        );
    }
    #[test]
    fn test3() {
        assert_eq!(
            Solution::peak_index_in_a_mountain_array(vec![0, 10, 5, 0]),
            1
        );
    }
}
