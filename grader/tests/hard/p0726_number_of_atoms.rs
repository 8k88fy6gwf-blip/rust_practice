#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example_1() {
        assert_eq!(Solution::count_of_atoms("H2O".to_string()), "H2O");
    }
    #[test]
    fn example_2() {
        assert_eq!(Solution::count_of_atoms("Mg(OH)2".to_string()), "H2MgO2");
    }
    #[test]
    fn example_3() {
        assert_eq!(Solution::count_of_atoms("K4(ON(SO3)2)2".to_string()), "K4N2O14S4");
    }
    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_of_atoms("H".to_string()), "H");
        assert_eq!(Solution::count_of_atoms("C6H12O6".to_string()), "C6H12O6");
        assert_eq!(Solution::count_of_atoms("Fe3O4".to_string()), "Fe3O4");
        assert_eq!(Solution::count_of_atoms("(H2O)2".to_string()), "H4O2");
        assert_eq!(Solution::count_of_atoms("((H)2)3".to_string()), "H6");
    }
}
