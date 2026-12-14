//! # 0088. Merge Sorted Array
//! 来源: LeetCode | 链接: https://leetcode.com/problems/merge-sorted-array/description/
//! 难度: Easy ｜ 标签: Array, Two Pointer, Sorting,
//! 归属: Quest · Sorting Quiz - Q1 | Date: 2026-12-14

pub struct Solution;

impl Solution {
    pub fn merge(nums1: &mut Vec<i32>, m: i32, nums2: &mut Vec<i32>, n: i32) {
        let m = m as usize;
        let n = n as usize;
        let mut buf = vec![0; m + n];
        let (mut p, mut idx, mut q) = (0_usize, 0_usize, 0_usize);
        while p < m && q < n {
            if nums1[p] <= nums2[q] {
                buf[idx] = nums1[p];
                p += 1;
            } else {
                buf[idx] = nums2[q];
                q += 1;
            }
            idx += 1;
        }
        while p < m {
            buf[idx] = nums1[p];
            idx += 1;
            p += 1;
        }
        while q < n {
            buf[idx] = nums2[q];
            idx += 1;
            q += 1;
        }
        nums1.copy_from_slice(&buf);
    }
    pub fn sort_array(nums: Vec<i32>) -> Vec<i32> {
        let mut nums = nums;
        // Solution::quick_sort_hoare(&mut nums);
        // Solution::quick_sort_three_part(&mut nums);
        Solution::quick_sort_three_part(&mut nums);
        nums
    }
    // 快排
    // lomuto 平均 O(n logn) 最坏 O(n^2)
    pub fn partition_lomuto(nums: &mut [i32]) -> usize {
        let pivot = nums[nums.len() - 1];
        let mut store = 0;
        for i in 0..nums.len() - 1 {
            if nums[i] < pivot {
                nums.swap(store, i);
                store += 1;
            }
        }
        nums.swap(store, nums.len() - 1);
        store
    }
    pub fn quick_sort_lomuto(nums: &mut [i32]) {
        if nums.len() <= 1 {
            return;
        }
        let p = Solution::partition_lomuto(nums);
        Solution::quick_sort_lomuto(&mut nums[..p]);
        Solution::quick_sort_lomuto(&mut nums[p + 1..]);
    }

    // hoare 平均 O(nlogn) 最坏 O(n^2)
    // swap 比 lomuto 少, 实际效果更快
    pub fn partition_hoare(nums: &mut [i32]) -> usize {
        let pivot = nums[nums.len() / 2];
        let (mut lo, mut hi) = (0usize, nums.len() - 1);
        loop {
            while nums[lo] < pivot {
                lo += 1;
            }
            while nums[hi] > pivot {
                hi -= 1;
            }
            if lo >= hi {
                return hi;
            }
            nums.swap(lo, hi);
            lo += 1;
            hi -= 1;
        }
    }
    pub fn quick_sort_hoare(nums: &mut [i32]) {
        if nums.len() <= 1 {
            return;
        }
        let p = Solution::partition_hoare(nums);
        Solution::quick_sort_lomuto(&mut nums[..=p]);
        Solution::quick_sort_lomuto(&mut nums[p + 1..]);
    }

    // 三路分区
    pub fn quick_sort_three_part(nums: &mut [i32]) {
        if nums.len() <= 1 {
            return;
        }
        // 三路分区: [lo, lt) < pivot, [lt, gt] == pivot, (gt, hi) > pivot
        let pivot = nums[nums.len() / 2];
        let (mut lt, mut i, mut gt) = (0usize, 0usize, nums.len() - 1);
        while i <= gt {
            if nums[i] < pivot {
                nums.swap(lt, i);
                lt += 1;
                i += 1;
            } else if nums[i] > pivot {
                nums.swap(i, gt);
                gt -= 1;
            } else {
                i += 1;
            }
        }
        Solution::quick_sort_three_part(&mut nums[..lt]);
        Solution::quick_sort_three_part(&mut nums[gt + 1..]);
    }

    // 迭代版本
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
    pub fn quick_sort_with_iter(nums: &mut [i32]) {
        if nums.len() <= 1 {
            return;
        }
        let mut stack: Vec<(usize, usize)> = vec![(0, nums.len() - 1)];

        while let Some((lo, hi)) = stack.pop() {
            if lo >= hi {
                continue;
            }

            // 三数取中选 pivot, 规避有序数组退化
            let mid = lo + (hi - lo) / 2;
            let pivot = Solution::median_of_three(nums[lo], nums[mid], nums[hi]);

            // 三路分区
            let (mut lt, mut i, mut gt) = (lo, lo, hi);
            while i <= gt {
                if nums[i] < pivot {
                    nums.swap(lt, i);
                    lt += 1;
                    i += 1;
                } else if nums[i] > pivot {
                    nums.swap(i, gt);
                    gt -= 1;
                } else {
                    i += 1;
                }
            }

            if lt - lo > hi - gt {
                stack.push((lo, lt.wrapping_sub(1)));
                stack.push((gt + 1, hi));
            } else {
                stack.push((gt + 1, hi));
                stack.push((lo, lt.wrapping_sub(1)));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::sort_array(vec![5, 2, 3, 1]), vec![1, 2, 3, 5]);
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::sort_array(vec![5, 1, 1, 2, 0, 0]),
            vec![0, 0, 1, 1, 2, 5]
        );
    }
}
