//! # 0206. Reverse Linked List
//! 来源: LeetCode | 链接: https://leetcode.com/problems/reverse-linked-list/description/
//! 难度: Easy ｜ 标签: Linked List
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
    pub fn reverse_list(head: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
        if head.is_none() {
            return head;
        }
        let mut dummy = Box::new(ListNode::new(0));

        let mut cur = head;
        let dummy_cur = &mut dummy;

        while let Some(mut node) = cur {
            cur = node.next.take();

            node.next = dummy_cur.next.take();
            dummy_cur.next = Some(node);
        }

        dummy.next
    }
}
