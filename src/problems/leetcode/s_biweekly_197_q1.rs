use core::num;

pub struct Solution;

impl Solution {
    pub fn candy_distruction(num_adults: i32, num_children: i32) -> i32 {
        let n_a = num_adults / 4;
        let n_c = num_children / 8;

        let mod_a = num_adults % 4;

        if n_a >= n_c {
            return (n_c) * 5;
        }
        let sub_c = num_children - (n_a * 8) - (8 - mod_a + 4);
        if sub_c < 0 {
            return n_a * 5;
        }
        let n = sub_c / 12;

        (n + n_a + 1) * 5
    }

    pub fn decrpt_message(s: String) -> String {
        let mut ans = String::new();

        fn resolve(s: &str) -> String {
            let s_arr = s.split("#").collect::<Vec<&str>>();

            let k = s_arr[1].to_string().parse::<usize>().unwrap() % 26;

            s_arr[0]
                .chars()
                .map(|x| (x as u8 - b'a') as usize)
                .map(|x| (x + 26 - k) % 26)
                .map(|x| (b'a' + x as u8) as char)
                .into_iter()
                .collect::<String>()
        }

        let s_arr: Vec<&str> = s.split(" ").collect();
        let mut cnt = 0;
        for &s in &s_arr {
            if cnt > 0 {
                ans += " ";
            }
            ans += &resolve(s);
            cnt += 1;
        }
        ans
    }

    pub fn rearrange_array(nums: Vec<i32>, k: i64) -> Vec<i32> {
        let mut nums = nums;
        nums.sort();

        let mut flag = false;
        let mut prefix_sum = 0;
        for i in 0..nums.len() {
            prefix_sum += nums[i] as i64;
            if prefix_sum == k {
                if i < nums.len() - 1 {
                    let mut f = false;
                    for j in i + 1..nums.len() {
                        if nums[i] != nums[j] {
                            nums.swap(i, j);
                            f = true;
                        }
                    }
                    if f {
                        break;
                    }
                }
                flag = true;
                break;
            }
            if prefix_sum > k {
                break;
            }
        }
        if flag { vec![] } else { nums }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // #[test]
    // fn test1() {
    //     assert_eq!(Solution::candy_distruction(9, 15), 5);
    // }
    // #[test]
    // fn test2() {
    //     assert_eq!(Solution::candy_distruction(6, 16), 5);
    // }
    // #[test]
    // fn test3() {
    //     assert_eq!(Solution::candy_distruction(0, 12), 5);
    // }

    // #[test]
    // fn test4() {
    //     assert_eq!(
    //         Solution::decrpt_message("abc#1".to_string()),
    //         "zab".to_string()
    //     )
    // }
    // #[test]
    // fn test5() {
    //     assert_eq!(
    //         Solution::decrpt_message("az#2 bcd#27".to_string()),
    //         "yx abc".to_string()
    //     )
    // }
}
