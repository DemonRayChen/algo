//! # 0106. Construct Binary Tree from Inorder and Postorder Traversal
//! 来源: LeetCode | 链接: https://leetcode.com/problems/construct-binary-tree-from-inorder-and-postorder-traversal/description/
//! 难度: Medium | 标签: Divide and Conquer, Tree, Binary Tree, HashTable
//! 归属: Quest · Divide and Conquer - Q2 | Date: 2026-12-13

#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

use std::cell::RefCell;
use std::rc::Rc;

pub struct Solution;
impl Solution {
    pub fn build_tree(inorder: Vec<i32>, postorder: Vec<i32>) -> Option<Rc<RefCell<TreeNode>>> {
        if inorder.is_empty() {
            return None;
        }

        // 时间 O(n^2)
        // // 1. postorder 最后一个 是根
        // let root_val = postorder[postorder.len() - 1];
        // // 2. 在 inorder 中定位根，切左右
        // let mid = inorder.iter().position(|&x| x == root_val).unwrap();
        //
        // // 3. 递归构建左右子树 (to_vec 切出子数组，直观但是有拷贝)
        // let left = Self::build_tree(inorder[..mid].to_vec(), postorder[..mid].to_vec());
        // let right = Self::build_tree(
        //     inorder[mid + 1..].to_vec(),
        //     postorder[mid..postorder.len() - 1].to_vec(),
        // );
        // Some(Rc::new(RefCell::new(TreeNode {
        //     val: root_val,
        //     left,
        //     right,
        // })))

        let n = inorder.len();
        let index: std::collections::HashMap<i32, usize> =
            inorder.iter().enumerate().map(|(i, &v)| (v, i)).collect();

        build(&inorder, &postorder, 0, n, 0, n, &index)
    }
}
use std::collections::HashMap;
fn build(
    inorder: &[i32],
    postorder: &[i32],
    in_l: usize,
    in_r: usize,
    post_l: usize,
    post_r: usize,
    index: &HashMap<i32, usize>,
) -> Option<Rc<RefCell<TreeNode>>> {
    if in_l == in_r {
        return None;
    }

    let root_val = postorder[post_r - 1];
    let in_pos = index[&root_val];
    let left_size = in_pos - in_l;

    let left = build(
        inorder,
        postorder,
        in_l,
        in_pos,
        post_l,
        post_l + left_size,
        index,
    );
    let right = build(
        inorder,
        postorder,
        in_pos + 1,
        in_r,
        post_l + left_size,
        post_r - 1,
        index,
    );

    Some(Rc::new(RefCell::new(TreeNode {
        val: root_val,
        left,
        right,
    })))
}
