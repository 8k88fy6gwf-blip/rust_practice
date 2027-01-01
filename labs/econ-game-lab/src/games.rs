//! 2x2 normal-form games: pure Nash equilibria and mixed strategies.

#[derive(Debug, Clone, Copy)]
pub struct Game2x2 {
    /// payoffs[row_action][col_action] = (row_payoff, col_payoff)
    pub payoffs: [[(f64, f64); 2]; 2],
}

impl Game2x2 {
    pub fn pure_nash(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let eps = 1e-12;
        for a in 0..2 {
            for b in 0..2 {
                let row_ok = self.payoffs[a][b].0 + eps >= self.payoffs[1 - a][b].0;
                let col_ok = self.payoffs[a][b].1 + eps >= self.payoffs[a][1 - b].1;
                if row_ok && col_ok { out.push((a, b)); }
            }
        }
        out
    }

    pub fn mixed_nash(&self) -> Option<([f64; 2], [f64; 2])> {
        let r00 = self.payoffs[0][0].0;
        let r01 = self.payoffs[0][1].0;
        let r10 = self.payoffs[1][0].0;
        let r11 = self.payoffs[1][1].0;
        let c00 = self.payoffs[0][0].1;
        let c01 = self.payoffs[0][1].1;
        let c10 = self.payoffs[1][0].1;
        let c11 = self.payoffs[1][1].1;
        let den_row = r00 - r01 - r10 + r11;
        let den_col = c00 - c10 - c01 + c11;
        if den_row.abs() < 1e-12 || den_col.abs() < 1e-12 { return None; }
        let p = (c11 - c10) / den_col; // prob row plays action 0
        let q = (r11 - r01) / den_row; // prob col plays action 0
        if !(0.0..=1.0).contains(&p) || !(0.0..=1.0).contains(&q) { return None; }
        Some(([p, 1.0 - p], [q, 1.0 - q]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coordination_has_two_pure_nash() {
        let game = Game2x2 { payoffs: [
            [(2.0, 2.0), (0.0, 0.0)],
            [(0.0, 0.0), (1.0, 1.0)],
        ] };
        assert_eq!(game.pure_nash(), vec![(0, 0), (1, 1)]);
    }

    #[test]
    fn matching_pennies_mixed_equilibrium() {
        let game = Game2x2 { payoffs: [
            [(1.0, -1.0), (-1.0, 1.0)],
            [(-1.0, 1.0), (1.0, -1.0)],
        ] };
        assert!(game.pure_nash().is_empty());
        let (p, q) = game.mixed_nash().unwrap();
        assert!((p[0] - 0.5).abs() < 1e-12 && (q[0] - 0.5).abs() < 1e-12);
    }
}
