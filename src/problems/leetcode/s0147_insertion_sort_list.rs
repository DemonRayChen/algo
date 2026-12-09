//! # 0147. Insertion Sort List
//! 来源: LeetCode | 链接: https://leetcode.com/problems/insertion-sort-list/description/
//! 难度: Easy ｜ 标签: Linked List, Sorting
//! 归属: Quest · Linked List - Q3 | Date: 2026-12--03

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
    pub fn insertion_sort_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(-10000));
        let mut cur = head;

        while let Some(mut node) = cur {
            cur = node.next.take();

            let mut prev = &mut dummy;
            while prev.next.is_some() && prev.next.as_ref().unwrap().val < node.val {
                prev = prev.next.as_mut().unwrap();
            }

            node.next = prev.next.take();
            prev.next = Some(node);
        }

        dummy.next
    }
}
