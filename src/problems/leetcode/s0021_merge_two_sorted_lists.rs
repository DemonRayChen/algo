//! # 0021. Merge Two Sorted Lists
//! 来源: LeetCode | 链接: https://leetcode.com/problems/merge-two-sorted-lists/description/
//! 难度: Easy ｜ 标签: Linked List, Recursion
//! 归属: Quest · Recursion - Q1 | Date: 2026-12-17

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
    pub val: i32,
    pub next: Option<Box<ListNode>>,
}

impl ListNode {
    #[inline]
    fn new(val: i32) -> Self {
        ListNode { next: None, val }
    }
}

pub struct Solution;

impl Solution {
    pub fn merge_two_lists(
        list1: Option<Box<ListNode>>,
        list2: Option<Box<ListNode>>,
    ) -> Option<Box<ListNode>> {
        match (list1, list2) {
            (None, None) => None,
            (Some(node), None) => Some(node),
            (None, Some(node)) => Some(node),
            (Some(mut node1), Some(mut node2)) => {
                if node1.val < node2.val {
                    node1.next = Solution::merge_two_lists(node1.next.take(), Some(node2));
                    Some(node1)
                } else {
                    node2.next = Solution::merge_two_lists(Some(node1), node2.next.take());
                    Some(node2)
                }
            }
        }
    }
}
