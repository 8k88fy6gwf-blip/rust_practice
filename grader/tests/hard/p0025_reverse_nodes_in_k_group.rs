#[cfg(test)]
mod tests {
    use super::*;
    fn from_vec(v: &[i32]) -> Option<Box<ListNode>> {
        let mut head = None;
        for &x in v.iter().rev() {
            head = Some(Box::new(ListNode { val: x, next: head }));
        }
        head
    }
    fn to_vec(mut head: Option<Box<ListNode>>) -> Vec<i32> {
        let mut out = Vec::new();
        while let Some(node) = head {
            out.push(node.val);
            head = node.next;
        }
        out
    }
    #[test]
    fn examples() {
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(& [1, 2, 3, 4, 5]), 2)), vec![2, 1,
            4, 3, 5]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(& [1, 2, 3, 4, 5]), 3)), vec![3, 2,
            1, 4, 5]
        );
    }
    #[test]
    fn edge_cases() {
        assert_eq!(to_vec(Solution::reverse_k_group(None, 3)), Vec::< i32 >::new());
        assert_eq!(to_vec(Solution::reverse_k_group(from_vec(& [1]), 1)), vec![1]);
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(& [1, 2, 3]), 1)), vec![1, 2, 3]
        );
        assert_eq!(to_vec(Solution::reverse_k_group(from_vec(& [1, 2]), 5)), vec![1, 2]);
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(& [1, 2, 3, 4, 5, 6]), 3)), vec![3,
            2, 1, 6, 5, 4]
        );
        assert_eq!(
            to_vec(Solution::reverse_k_group(from_vec(& [1, 2, 3, 4, 5, 6, 7]), 3)),
            vec![3, 2, 1, 6, 5, 4, 7]
        );
    }
}
