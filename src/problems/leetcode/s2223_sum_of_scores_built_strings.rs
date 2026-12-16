//! # 2223. Sum of Scores of Built Strings
//! 来源: LeetCode | 链接:
//! 难度: Hard ｜ 标签: KMP lps
//! 归属: Quest · Two Pointer - Q3 | Date: 2026-12-16

pub struct Solution;
impl Solution {
    pub fn sum_scores(s: String) -> i64 {
        let n = s.len();
        let b = s.as_bytes();
        const P: u64 = 131;

        let mut h = vec![0u64; n + 1];
        let mut pw = vec![1u64; n + 1];
        for i in 0..n {
            h[i + 1] = h[i].wrapping_mul(P).wrapping_add(b[i] as u64 + 1);
            pw[i + 1] = pw[i].wrapping_mul(P);
        }

        let range_hash =
            |l: usize, r: usize| -> u64 { h[r].wrapping_sub(h[l].wrapping_mul(pw[r - l])) };

        let mut total: i64 = 0;

        for i in 0..n {
            let mut lo = 0usize;
            let mut hi = n - i;
            while lo < hi {
                let mid = (lo + hi + 1).div_ceil(2);
                if range_hash(0, mid) == range_hash(i, i + mid) {
                    lo = mid;
                } else {
                    hi = mid - 1;
                }
            }

            total += lo as i64;
        }

        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test1() {
        assert_eq!(Solution::sum_scores("babab".to_string()), 9);
    }

    #[test]
    fn test2() {
        assert_eq!(Solution::sum_scores("azbazbzaz".to_string()), 14);
    }
}
