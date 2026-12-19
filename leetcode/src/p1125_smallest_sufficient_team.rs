//! LeetCode 1125. Smallest Sufficient Team (Hard)
//!
//! Compress each person's skills into a bitmask over the required skills and
//! run bitmask DP over subsets of covered skills, reconstructing the team.
//! Time: O(n * 2^m) plus O(m * 2^m) reconstruction, where m = req_skills.len().
//! Space: O(n * 2^m).

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn smallest_sufficient_team(req_skills: Vec<String>, people: Vec<Vec<String>>) -> Vec<i32> {
        let m = req_skills.len();
        if m == 0 {
            return Vec::new();
        }
        let full = (1usize << m) - 1;
        let size = 1usize << m;
        let n = people.len();

        let skill_id: HashMap<&str, usize> = req_skills
            .iter()
            .enumerate()
            .map(|(i, s)| (s.as_str(), i))
            .collect();

        let masks: Vec<usize> = people
            .iter()
            .map(|skills| {
                skills
                    .iter()
                    .fold(0usize, |mask, s| mask | (1usize << skill_id[s.as_str()]))
            })
            .collect();

        const INF: u8 = u8::MAX;
        // dp[i * size + mask] = minimum people among the first i people
        // needed to cover `mask`.
        let mut dp = vec![INF; (n + 1) * size];
        dp[0] = 0;

        for i in 0..n {
            let (prev_all, cur_all) = dp.split_at_mut((i + 1) * size);
            let prev = &prev_all[i * size..(i + 1) * size];
            let cur = &mut cur_all[..size];
            cur.copy_from_slice(prev);

            let person_mask = masks[i];
            for mask in 0..size {
                let used = prev[mask];
                if used == INF {
                    continue;
                }
                let next = mask | person_mask;
                if used + 1 < cur[next] {
                    cur[next] = used + 1;
                }
            }
        }

        // Reconstruct one optimal team by walking backwards through the stages.
        let mut team = Vec::new();
        let mut mask = full;
        let mut i = n;
        while i > 0 && mask != 0 {
            let prev = &dp[(i - 1) * size..i * size];
            let cur = &dp[i * size..(i + 1) * size];
            if cur[mask] != prev[mask] {
                let person_mask = masks[i - 1];
                let mut pre = 0usize;
                while pre < size {
                    if prev[pre] != INF && (pre | person_mask) == mask && prev[pre] + 1 == cur[mask]
                    {
                        break;
                    }
                    pre += 1;
                }
                team.push((i - 1) as i32);
                mask = pre;
            }
            i -= 1;
        }
        team.reverse();
        team
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covers(req: &[&str], people: &[Vec<String>], team: &[i32]) -> bool {
        let mut covered = std::collections::HashSet::new();
        for &idx in team {
            for s in &people[idx as usize] {
                covered.insert(s.as_str());
            }
        }
        req.iter().all(|s| covered.contains(s))
    }

    #[test]
    fn example_1() {
        let req = vec![
            "java".to_string(),
            "nodejs".to_string(),
            "reactjs".to_string(),
        ];
        let people = vec![
            vec!["java".to_string()],
            vec!["nodejs".to_string()],
            vec!["nodejs".to_string(), "reactjs".to_string()],
        ];
        let team = Solution::smallest_sufficient_team(req.clone(), people.clone());
        assert_eq!(team, vec![0, 2]);
        assert!(covers(&["java", "nodejs", "reactjs"], &people, &team));
    }

    #[test]
    fn example_2() {
        let req = vec![
            "algorithms".to_string(),
            "math".to_string(),
            "java".to_string(),
            "reactjs".to_string(),
            "csharp".to_string(),
            "aws".to_string(),
        ];
        let people = vec![
            vec![
                "algorithms".to_string(),
                "math".to_string(),
                "java".to_string(),
            ],
            vec![
                "algorithms".to_string(),
                "math".to_string(),
                "reactjs".to_string(),
            ],
            vec!["java".to_string(), "csharp".to_string(), "aws".to_string()],
            vec!["reactjs".to_string(), "csharp".to_string()],
            vec!["csharp".to_string(), "math".to_string()],
            vec!["aws".to_string(), "java".to_string()],
        ];
        let team = Solution::smallest_sufficient_team(req, people.clone());
        assert_eq!(team.len(), 2);
        assert!(covers(
            &["algorithms", "math", "java", "reactjs", "csharp", "aws"],
            &people,
            &team
        ));
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::smallest_sufficient_team(Vec::new(), Vec::new()),
            Vec::<i32>::new()
        );
        let req = vec!["a".to_string(), "b".to_string()];
        let people = vec![vec!["a".to_string(), "b".to_string()]];
        assert_eq!(Solution::smallest_sufficient_team(req, people), vec![0]);
    }
}
