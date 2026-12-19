#[cfg(test)]
mod tests {
    use super::*;
    fn tickets(pairs: &[(&str, &str)]) -> Vec<Vec<String>> {
        pairs.iter().map(|(a, b)| vec![a.to_string(), b.to_string()]).collect()
    }
    #[test]
    fn example_1() {
        let input = tickets(
            &[("MUC", "LHR"), ("JFK", "MUC"), ("SFO", "SJC"), ("LHR", "SFO")],
        );
        assert_eq!(
            Solution::find_itinerary(input), vec!["JFK", "MUC", "LHR", "SFO", "SJC"]
        );
    }
    #[test]
    fn example_2() {
        let input = tickets(
            &[
                ("JFK", "SFO"),
                ("JFK", "ATL"),
                ("SFO", "ATL"),
                ("ATL", "JFK"),
                ("ATL", "SFO"),
            ],
        );
        assert_eq!(
            Solution::find_itinerary(input), vec!["JFK", "ATL", "JFK", "SFO", "ATL",
            "SFO"]
        );
    }
    #[test]
    fn edge_cases() {
        let single = tickets(&[("JFK", "KUL")]);
        assert_eq!(Solution::find_itinerary(single), vec!["JFK", "KUL"]);
        let dup = tickets(&[("JFK", "A"), ("JFK", "A"), ("A", "JFK")]);
        assert_eq!(Solution::find_itinerary(dup), vec!["JFK", "A", "JFK", "A"]);
        let dead_end = tickets(&[("JFK", "KUL"), ("JFK", "NRT"), ("NRT", "JFK")]);
        assert_eq!(Solution::find_itinerary(dead_end), vec!["JFK", "NRT", "JFK", "KUL"]);
    }
}
