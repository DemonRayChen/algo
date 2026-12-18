//! # 0394. Decode String
//! 来源: LeetCode | 链接:
//! 难度: Medium ｜ 标签: Linked List, Recursion
//! 归属: Quest · Recursion - Q3 | Date: 2026-12-18

pub struct Solution;

impl Solution {
    pub fn decode_string(s: String) -> String {
        // let mut stack: Vec<char> = Vec::new();
        //
        // let chars = s.chars().collect::<Vec<char>>();
        // for &c in &chars {
        //     if c == ']' {
        //         let mut rev = Vec::new();
        //         while let Some(c) = stack.pop() {
        //             if c == '[' {
        //                 break;
        //             }
        //             rev.push(c);
        //         }
        //         let mut num = Vec::new();
        //         while let Some(&n) = stack.last() {
        //             if n.is_ascii_digit() {
        //                 num.insert(0, stack.pop().unwrap());
        //             } else {
        //                 break;
        //             }
        //         }
        //         let n: usize = num.iter().collect::<String>().parse().unwrap();
        //         rev.reverse();
        //         for _ in 0..n {
        //             for &v in &rev {
        //                 stack.push(v);
        //             }
        //         }
        //     } else {
        //         stack.push(c);
        //     }
        // }
        //
        // stack.into_iter().collect::<String>()

        // 迭代优化
        let mut stack: Vec<char> = Vec::new();
        for c in s.chars() {
            if c != ']' {
                stack.push(c);
                continue;
            }

            let mut inner = Vec::new();
            while let Some(ch) = stack.pop() {
                if ch == '[' {
                    break;
                }
                inner.push(ch);
            }

            inner.reverse();

            let mut n = 0usize;
            let mut place = 1;
            while let Some(&ch) = stack.last() {
                if let Some(d) = ch.to_digit(10) {
                    stack.pop();
                    n += d as usize * place;
                    place *= 10;
                } else {
                    break;
                }
            }

            for _ in 0..n {
                stack.extend_from_slice(&inner);
            }
        }
        stack.into_iter().collect()

        // 递归实现
        // let chars: Vec<char> = s.chars().collect();
        // Solution::decode(&chars, &mut 0)
    }

    pub fn decode(chars: &[char], pos: &mut usize) -> String {
        let mut result = String::new();
        let mut num = 0_usize;

        while *pos < chars.len() {
            match chars[*pos] {
                c if c.is_ascii_digit() => {
                    num = num * 10 + (c as usize - '0' as usize);
                    *pos += 1;
                }
                '[' => {
                    *pos += 1;
                    let inner = Solution::decode(chars, pos);
                    result.push_str(&inner.repeat(num));
                    num = 0;
                }
                ']' => {
                    *pos += 1;
                    return result; // 当前层结束
                }
                c => {
                    result.push(c);
                    *pos += 1;
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(
            Solution::decode_string("3[a]2[bc]".to_string()),
            "aaabcbc".to_string()
        );
    }
    #[test]
    fn test2() {
        assert_eq!(
            Solution::decode_string("3[a2[c]]".to_string()),
            "accaccacc".to_string()
        );
    }
    #[test]
    fn test3() {
        assert_eq!(
            Solution::decode_string("2[abc]3[cd]ef".to_string()),
            "abcabccdcdcdef".to_string()
        );
    }
}
