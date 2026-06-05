#[derive(Clone)]
pub struct QAPProblem {
    pub name: &'static str,
    pub n: usize,
    pub dist: Vec<Vec<f32>>,
    pub flow: Vec<Vec<f32>>,
    pub optimal_cost: f32,
}

impl QAPProblem {

    pub fn nug5() -> Self {
        let n = 5usize;
        let flow: Vec<Vec<f32>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| if i == j { 0.0 } else { 1.0 })
                    .collect()
            })
            .collect();

        let scale = 2.5f32;
        let dist: Vec<Vec<f32>> = (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| scale * (i as isize - j as isize).unsigned_abs() as f32)
                    .collect()
            })
            .collect();
        Self {
            name: "bench5-opt100",
            n,
            dist,
            flow,
            optimal_cost: 100.0,
        }
    }

    #[inline]
    pub fn size(&self) -> usize {
        self.n
    }

    pub fn cost(&self, perm: &[usize]) -> f32 {
        debug_assert_eq!(perm.len(), self.n);
        let mut z = 0.0f32;
        for i in 0..self.n {
            for j in 0..self.n {
                z += self.flow[i][j] * self.dist[perm[i]][perm[j]];
            }
        }
        z
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn for_each_permutation(n: usize, mut f: impl FnMut(&[usize])) {
        let mut p: Vec<usize> = (0..n).collect();
        loop {
            f(&p);
            if !next_permutation(&mut p) {
                break;
            }
        }
    }

    fn next_permutation(a: &mut [usize]) -> bool {
        let n = a.len();
        if n < 2 {
            return false;
        }
        let mut i = n - 1;
        while i > 0 && a[i - 1] >= a[i] {
            i -= 1;
        }
        if i == 0 {
            return false;
        }
        let pivot = i - 1;
        let mut j = n - 1;
        while a[j] <= a[pivot] {
            j -= 1;
        }
        a.swap(pivot, j);
        a[pivot + 1..].reverse();
        true
    }

    #[test]
    fn nug5_brute_matches_optimal_cost() {
        let q = QAPProblem::nug5();
        let mut best = f32::INFINITY;
        for_each_permutation(q.n, |p| {
            best = best.min(q.cost(p));
        });
        assert!(
            (best - q.optimal_cost).abs() < 1e-2,
            "expected min cost {}, got {}",
            q.optimal_cost,
            best
        );
    }
}
