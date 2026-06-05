#[derive(Clone, Debug)]
pub struct FlatOp {
    pub job: usize,
    pub step: usize,
    pub machine: usize,
    pub proc_time: u32,
}

#[derive(Clone)]
pub struct JSSPProblem {
    pub name: &'static str,
    pub num_jobs: usize,
    pub num_machines: usize,
    pub jobs: Vec<Vec<(usize, u32)>>,
    pub flat: Vec<FlatOp>,
    pub optimal_makespan: f32,
}

fn build_flat(jobs: &[Vec<(usize, u32)>]) -> Vec<FlatOp> {
    let mut flat = Vec::new();
    for (j, job) in jobs.iter().enumerate() {
        for (step, &(machine, proc_time)) in job.iter().enumerate() {
            flat.push(FlatOp {
                job: j,
                step,
                machine,
                proc_time,
            });
        }
    }
    flat
}

impl JSSPProblem {

    pub fn la01() -> Self {
        let jobs = vec![
            vec![(0, 21), (1, 53), (2, 95), (3, 55), (4, 34)],
            vec![(0, 21), (2, 52), (3, 16), (4, 26), (1, 71)],
            vec![(1, 39), (3, 98), (0, 42), (2, 31), (4, 12)],
            vec![(1, 77), (0, 55), (4, 79), (2, 66), (3, 77)],
            vec![(2, 83), (3, 34), (4, 64), (1, 19), (0, 37)],
            vec![(1, 54), (2, 43), (4, 79), (0, 92), (3, 62)],
            vec![(3, 69), (4, 77), (1, 87), (2, 87), (0, 93)],
            vec![(2, 38), (0, 60), (1, 41), (3, 24), (4, 83)],
            vec![(3, 17), (1, 49), (4, 25), (0, 44), (2, 98)],
            vec![(4, 77), (3, 79), (2, 43), (1, 75), (0, 96)],
        ];
        let flat = build_flat(&jobs);
        Self {
            name: "LA01",
            num_jobs: 10,
            num_machines: 5,
            jobs,
            flat,
            optimal_makespan: 666.0,
        }
    }

    #[inline]
    pub fn num_ops(&self) -> usize {
        self.flat.len()
    }


    pub fn makespan(&self, keys: &[f32]) -> f32 {
        assert_eq!(keys.len(), self.flat.len(), "keys length must match total operations");
        let nj = self.num_jobs;
        let nm = self.num_machines;
        let mut job_next = vec![0usize; nj];
        let mut job_ready = vec![0u32; nj];
        let mut machine_ready = vec![0u32; nm];
        let total = self.flat.len();

        for _ in 0..total {
            let mut best_gid: Option<usize> = None;
            let mut best_key = f32::INFINITY;
            for (gid, op) in self.flat.iter().enumerate() {
                if job_next[op.job] != op.step {
                    continue;
                }
                let k = keys[gid];
                if k < best_key - 1e-9 {
                    best_key = k;
                    best_gid = Some(gid);
                } else if (k - best_key).abs() < 1e-9 {
                    match best_gid {
                        None => best_gid = Some(gid),
                        Some(bg) if gid < bg => best_gid = Some(gid),
                        _ => {}
                    }
                }
            }
            let gid = best_gid.expect("JSSP decode: no eligible operation");
            let op = &self.flat[gid];
            let start = job_ready[op.job].max(machine_ready[op.machine]);
            let end = start + op.proc_time;
            job_ready[op.job] = end;
            machine_ready[op.machine] = end;
            job_next[op.job] += 1;
        }
        machine_ready.iter().copied().max().unwrap_or(0) as f32
    }
}
