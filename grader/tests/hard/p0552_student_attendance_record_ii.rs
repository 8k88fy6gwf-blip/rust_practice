#[cfg(test)]
mod tests {
    use super::*;
    fn brute(n: usize) -> i32 {
        let mut count = 0i32;
        let total = 3usize.pow(n as u32);
        for mut code in 0..total {
            let mut a_count = 0;
            let mut run_l = 0;
            let mut ok = true;
            for _ in 0..n {
                match code % 3 {
                    0 => {
                        run_l = 0;
                    }
                    1 => {
                        a_count += 1;
                        if a_count > 1 {
                            ok = false;
                            break;
                        }
                        run_l = 0;
                    }
                    _ => {
                        run_l += 1;
                        if run_l >= 3 {
                            ok = false;
                            break;
                        }
                    }
                }
                code /= 3;
            }
            if ok {
                count += 1;
            }
        }
        count
    }
    #[test]
    fn examples() {
        assert_eq!(Solution::check_record(1), 3);
        assert_eq!(Solution::check_record(2), 8);
        assert_eq!(Solution::check_record(10101), 183236316);
    }
    #[test]
    fn edge_and_brute_force() {
        assert_eq!(Solution::check_record(0), 1);
        assert_eq!(Solution::check_record(3), 19);
        for n in 0..=7usize {
            assert_eq!(Solution::check_record(n as i32), brute(n), "n = {}", n);
        }
    }
}
