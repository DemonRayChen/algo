//! # 0463. Island Perimeter
//! 来源: LeetCode | 链接: https://leetcode.com/problems/island-perimeter/description/
//! 难度: Easy ｜ 标签: DFS
//! 归属: Quest · DFS - Q4 | Date: 2026-12-28

pub struct Solution;
impl Solution {
    pub fn island_perimeter(grid: Vec<Vec<i32>>) -> i32 {
        // let row = grid.len();
        // let col = grid[0].len();
        // let mut visited = vec![vec![false; col]; row];
        //
        // let directions: Vec<(usize, usize)> = vec![(0, 1), (1, 0)];
        //
        // let mut stack: Vec<(usize, usize)> = vec![(0, 0)];
        // let mut ans = 0;
        // while let Some((r, c)) = stack.pop() {
        //     if visited[r][c] {
        //         continue;
        //     }
        //     visited[r][c] = true;
        //
        //     if grid[r][c] == 1 {
        //         ans += 4;
        //     }
        //     for &(x, y) in &directions {
        //         let next_row = x + r;
        //         let next_col = y + c;
        //         if next_row < row && next_col < col {
        //             stack.push((next_row, next_col));
        //             if grid[next_row][next_col] == 1 && grid[r][c] == 1 {
        //                 ans -= 2;
        //             }
        //         }
        //     }
        // }
        //
        // ans

        let mut island_cnt = 0;
        let mut connected = 0;
        let row = grid.len();
        let col = grid[0].len();
        for i in 0..row {
            for j in 0..col {
                if grid[i][j] == 1 {
                    island_cnt += 1;
                    if i < row - 1 && grid[i + 1][col] == 1 {
                        connected += 1;
                    }
                    if j < col - 1 && grid[i][j + 1] == 1 {
                        connected += 1;
                    }
                }
            }
        }

        island_cnt * 4 - connected * 2
    }
}
