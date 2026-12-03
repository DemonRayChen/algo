//! # 0083. Remove Duplicates from Sorted List
//! 来源: LeetCode | 链接: https://leetcode.com/problems/remove-duplicates-from-sorted-list/description/
//! 难度: Easy ｜ 标签: Linked List
//! 归属: Quest · Linked List - Q1 | Date: 2026-12--03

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
    pub fn delete_duplicates(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        let mut dummy = Box::new(ListNode::new(300));
        dummy.next = head;

        let mut cur = &mut dummy;

        while let Some(mut node) = cur.next.take() {
            if let Some(next_node) = node.next.as_deref()
                && node.val == next_node.val
            {
                node.next = node.next.take().unwrap().next;
                cur.next = Some(node);
                continue;
            }

            cur.next = Some(node);
            cur = cur.next.as_mut().unwrap();
        }

        dummy.next
    }
}
