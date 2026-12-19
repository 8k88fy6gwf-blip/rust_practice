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
        let req = vec!["java".to_string(), "nodejs".to_string(), "reactjs".to_string(),];
        let people = vec![
            vec!["java".to_string()], vec!["nodejs".to_string()], vec!["nodejs"
            .to_string(), "reactjs".to_string()],
        ];
        let team = Solution::smallest_sufficient_team(req.clone(), people.clone());
        assert_eq!(team, vec![0, 2]);
        assert!(covers(& ["java", "nodejs", "reactjs"], & people, & team));
    }
    #[test]
    fn example_2() {
        let req = vec![
            "algorithms".to_string(), "math".to_string(), "java".to_string(), "reactjs"
            .to_string(), "csharp".to_string(), "aws".to_string(),
        ];
        let people = vec![
            vec!["algorithms".to_string(), "math".to_string(), "java".to_string(),],
            vec!["algorithms".to_string(), "math".to_string(), "reactjs".to_string(),],
            vec!["java".to_string(), "csharp".to_string(), "aws".to_string()],
            vec!["reactjs".to_string(), "csharp".to_string()], vec!["csharp".to_string(),
            "math".to_string()], vec!["aws".to_string(), "java".to_string()],
        ];
        let team = Solution::smallest_sufficient_team(req, people.clone());
        assert_eq!(team.len(), 2);
        assert!(
            covers(& ["algorithms", "math", "java", "reactjs", "csharp", "aws"], &
            people, & team)
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::smallest_sufficient_team(Vec::new(), Vec::new()), Vec::< i32
            >::new()
        );
        let req = vec!["a".to_string(), "b".to_string()];
        let people = vec![vec!["a".to_string(), "b".to_string()]];
        assert_eq!(Solution::smallest_sufficient_team(req, people), vec![0]);
    }
}
