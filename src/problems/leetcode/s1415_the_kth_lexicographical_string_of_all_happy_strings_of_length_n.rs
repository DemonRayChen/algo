//! # 1415. The k-th Lexicographical String of All Happy Strings of Length n
//! 来源: LeetCode | 链接: https://leetcode.com/problems/the-k-th-lexicographical-string-of-all-happy-strings-of-length-n/description/
//! 难度: Medium ｜ 标签: Backtracking
//! 归属: Quest · Backtracking - Q3 | Date: 2026-12-21

pub struct Solution;

impl Solution {
    pub fn get_happy_string(n: i32, k: i32) -> String {
        let mut res: String = "".to_string();
        let mut item: Vec<char> = Vec::new();
        let k = k as usize;
        let mut cnt = 0_usize;

        Self::backtracking(&mut res, &mut item, &mut cnt, n as usize, k);

        res
    }

    pub fn backtracking(
        res: &mut String,
        item: &mut Vec<char>,
        cnt: &mut usize,
        end: usize,
        k: usize,
    ) {
        if item.len() == end {
            *cnt += 1;
            if *cnt == k {
                *res = item.iter().collect::<String>();
            }
            return;
        }

        if *cnt == k {
            return;
        }

        for c in ['a', 'b', 'c'] {
            if item.last() == Some(&c) {
                continue;
            }
            item.push(c);
            Self::backtracking(res, item, cnt, end, k);
            item.pop();
        }

        // match item.last() {
        //     Some(&top) => match top {
        //         'a' => {
        //             item.push('b');
        //             Self::backtracking(res, item, end);
        //             item.pop();
        //             item.push('c');
        //             Self::backtracking(res, item, end);
        //             item.pop()
        //         }
        //         'b' => {
        //             item.push('a');
        //             Self::backtracking(res, item, end);
        //             item.pop();
        //             item.push('c');
        //             Self::backtracking(res, item, end);
        //             item.pop();
        //         }
        //         'c' => {
        //             item.push('a');
        //             Self::backtracking(res, item, end);
        //             item.pop();
        //             item.push('b');
        //             Self::backtracking(res, item, end);
        //             item.pop();
        //         }
        //         _ => {}
        //     },
        //     None => {
        //         item.push('a');
        //         Self::backtracking(res, item, end);
        //         item.pop();
        //         item.push('b');
        //         Self::backtracking(res, item, end);
        //         item.pop();
        //         item.push('c');
        //         Self::backtracking(res, item, end);
        //         item.pop();
        //     }
        // }
    }
}
