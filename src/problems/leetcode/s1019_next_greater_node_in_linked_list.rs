//! # 1019. Next Greater Node In Linked List
//! 来源: LeetCode | 链接: https://leetcode.com/problems/next-greater-node-in-linked-list/description/
//! 难度: Medium ｜ 标签: Array, Linked List, Stack, Monotonic Stack,
//! 归属: Quest · ds quiz - Q1 | Date: 2026-12-05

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
    pub fn next_larger_nodes(head: Option<Box<ListNode>>) -> Vec<i32> {
        // if head.is_none() {
        //     return vec![];
        // }
        // let mut ans = Vec::new();
        // let mut cur = head;
        // while let Some(node) = cur {
        //     ans.push(node.val);
        //     cur = node.next;
        // }
        // let mut last_larger = 0;
        // for i in 0..ans.len() {
        //     if last_larger > ans[i] && i > 0 && ans[i] > ans[i - 1] {
        //         ans[i] = last_larger;
        //         continue;
        //     }
        //     let mut flag = false;
        //     for j in i + 1..ans.len() {
        //         if ans[j] > ans[i] {
        //             flag = true;
        //             last_larger = ans[j];
        //             break;
        //         }
        //     }
        //     if !flag {
        //         last_larger = 0;
        //     }
        //     ans[i] = last_larger;
        // }
        // ans

        // 1. 链表 -> Vec：用 as_deref 借用遍历，不消耗链表
        let mut vals = Vec::new();
        let mut cur = head.as_deref(); // Option<&ListNode>
        while let Some(node) = cur {
            vals.push(node.val);
            cur = node.next.as_deref();
        }

        // 2. 单调栈：栈内存下标，对应 vals 严格递减
        let n = vals.len();
        let mut ans = vec![0; n];
        let mut stack: Vec<usize> = Vec::new();

        for (i, &x) in vals.iter().enumerate() {
            // 所有"比 x 小的等待者"等到答案了
            while let Some(&j) = stack.last() {
                if vals[j] < x {
                    ans[j] = x;
                    stack.pop();
                } else {
                    break;
                }
            }
            stack.push(i);
        }

        ans
    }
}
