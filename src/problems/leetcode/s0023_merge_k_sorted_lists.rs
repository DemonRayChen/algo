//! # 0023. Merge k Sorted Lists
//! 来源: LeetCode | 链接: https://leetcode.com/problems/merge-k-sorted-lists/description/
//! 难度: Medium ｜ 标签: Array, Binary Search
//! 归属: Quest · Sorting Quiz2 - Q2 | Date: 2026-12-14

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
    pub fn merge_k_lists(lists: Vec<Option<Box<ListNode>>>) -> Option<Box<ListNode>> {
        let mut lists = lists;
        Solution::merge_sort(&mut lists)
    }

    fn merge_sort(lists: &mut [Option<Box<ListNode>>]) -> Option<Box<ListNode>> {
        match lists.len() {
            0 => None,
            1 => std::mem::take(&mut lists[0]),
            _ => {
                let mid = lists.len() / 2;
                let (left, right) = lists.split_at_mut(mid);
                let a = Solution::merge_sort(left);
                let b = Solution::merge_sort(right);
                Solution::merge_two(a, b)
            }
        }
    }

    fn merge_two(a: Option<Box<ListNode>>, b: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;
        let (mut a, mut b) = (a, b);
        while a.is_some() && b.is_some() {
            if a.as_ref().unwrap().val <= b.as_ref().unwrap().val {
                let mut node = a.take().unwrap();
                a = node.next.take();
                tail.next = Some(node);
            } else {
                let mut node = b.take().unwrap();
                b = node.next.take();
                tail.next = Some(node);
            }
            tail = tail.next.as_mut().unwrap();
        }
        tail.next = a.or(b);
        dummy.next
    }
}
