//! # 0143. Reorder List
//! 来源: LeetCode | 链接: https://leetcode.com/problems/reorder-list/description/
//! 难度: Medium ｜ 标签: List
//! 归属: Quest · Recursion Quiz2 - Q1 | Date: 2026-12-22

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
    pub fn reorder_list(head: &mut Option<Box<ListNode>>) {
        // ── 边界：空链表或只有 1 个节点 ──
        if head.is_none() || head.as_ref().unwrap().next.is_none() {
            return;
        }

        // ── 第 1 步：数长度，找中点，拆成前后两半 ──
        let mut len = 0;
        {
            let mut cur = head.as_ref();
            while let Some(node) = cur {
                len += 1;
                cur = node.next.as_ref();
            }
        }

        let mid = (len + 1) / 2; // 前半段保留的节点数

        // 走到前半段的最后一个节点，把 next 摘下来作为后半段
        let mut cur = head.as_mut();
        for _ in 0..mid - 1 {
            if let Some(node) = cur {
                cur = node.next.as_mut();
            }
        }
        let mut second = cur.unwrap().next.take(); // 后半段

        // ── 第 2 步：反转后半段 ──
        let mut prev: Option<Box<ListNode>> = None;
        while let Some(mut node) = second {
            let next = node.next.take(); // 断开后继
            node.next = prev; // 指向前一个
            prev = Some(node);
            second = next;
        }
        let mut second = prev; // 反转后的后半段

        // ── 第 3 步：交替合并 ──
        let mut first = head.take(); // 取出前半段
        let mut dummy = Box::new(ListNode::new(0));
        let mut tail = &mut dummy;

        while second.is_some() {
            // 从前半段取一个
            if let Some(mut node) = first.take() {
                first = node.next.take();
                node.next = None;
                tail.next = Some(node);
                tail = tail.next.as_mut().unwrap();
            }
            // 从后半段取一个
            if let Some(mut node) = second.take() {
                second = node.next.take();
                node.next = None;
                tail.next = Some(node);
                tail = tail.next.as_mut().unwrap();
            }
        }
        tail.next = first; // 奇数长度时，前半段多一个，直接接上

        *head = dummy.next; // 写回 head
    }
}
