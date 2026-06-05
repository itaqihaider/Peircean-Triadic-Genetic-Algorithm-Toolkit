use plotters::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

const N: usize = 12;
const POPULATION_SIZE: usize = 600;
const MAX_GENERATIONS: usize = 2000;
const STAGNATION_LIMIT: usize = 500;
const CLUSTER_RADIUS: usize = 4;
const RUNS: usize = 20;
const OPTIMAL: u64 = 1652;
const OPTIMAL_EPS: f64 = 0.5;

fn had12_dist() -> [[u32; N]; N] {
    [
        [0,1,2,2,3,4,4,5,3,5,6,7],[1,0,1,1,2,3,3,4,2,4,5,6],
        [2,1,0,2,1,2,2,3,1,3,4,5],[2,1,2,0,1,2,2,3,3,3,4,5],
        [3,2,1,1,0,1,1,2,2,2,3,4],[4,3,2,2,1,0,2,3,3,1,2,3],
        [4,3,2,2,1,2,0,1,3,1,2,3],[5,4,3,3,2,3,1,0,4,2,1,2],
        [3,2,1,3,2,3,3,4,0,4,5,6],[5,4,3,3,2,1,1,2,4,0,1,2],
        [6,5,4,4,3,2,2,1,5,1,0,1],[7,6,5,5,4,3,3,2,6,2,1,0],
    ]
}

fn had12_flow() -> [[u32; N]; N] {
    [
        [0,3,4,6,8,5,6,6,5,1,4,6],[3,0,6,3,7,9,9,2,2,7,4,7],
        [4,6,0,2,6,4,4,4,2,6,3,6],[6,3,2,0,5,5,3,3,9,4,3,6],
        [8,7,6,5,0,4,3,4,5,7,6,7],[5,9,4,5,4,0,8,5,5,5,7,5],
        [6,9,4,3,3,8,0,6,8,4,6,7],[6,2,4,3,4,5,6,0,1,5,5,3],
        [5,2,2,9,5,5,8,1,0,4,5,2],[1,7,6,4,7,5,4,5,4,0,7,7],
        [4,4,3,3,6,7,6,5,5,7,0,9],[6,7,6,6,7,5,7,3,2,7,9,0],
    ]
}

fn qap_cost(perm: &[u8], dist: &[[u32; N]; N], flow: &[[u32; N]; N]) -> u64 {
    let mut cost = 0u64;
    for i in 0..N { for j in 0..N {
        cost += flow[perm[i] as usize][perm[j] as usize] as u64 * dist[i][j] as u64;
    }}
    cost
}

fn random_perm(rng: &mut impl Rng) -> Vec<u8> {
    let mut p: Vec<u8> = (0..N as u8).collect();
    p.shuffle(rng);
    p
}

#[derive(Clone)]
struct Individual { perm: Vec<u8>, cost: u64 }

struct Cluster { members: Vec<Individual> }

fn hamming(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b.iter()).filter(|(x, y)| x != y).count()
}

fn build_clusters(pop: &[Individual], radius: usize) -> Vec<Cluster> {
    let mut remaining = pop.to_vec();
    remaining.sort_by_key(|i| i.cost);
    let mut clusters = Vec::new();
    while !remaining.is_empty() {
        let center = remaining.remove(0);
        let mut members = vec![center.clone()];
        let mut rm = Vec::new();
        for (i, ind) in remaining.iter().enumerate() {
            if hamming(&center.perm, &ind.perm) <= radius { members.push(ind.clone()); rm.push(i); }
        }
        for &i in rm.iter().rev() { remaining.remove(i); }
        clusters.push(Cluster { members });
    }
    clusters
}

fn novel_crossover(p1: &[u8], p2: &[u8]) -> Vec<u8> {
    let mut offspring = vec![0u8; N];
    let mut used = [false; N];
    let mut left = 0usize;
    let mut right = N - 1;
    let mut s1 = 0usize;
    let mut s2 = N;
    while left <= right {
        while s1 < N {
            let g = p1[s1] as usize; s1 += 1;
            if !used[g] { offspring[left] = g as u8; used[g] = true; left += 1; break; }
        }
        if left > right { break; }
        loop {
            if s2 == 0 { break; }
            s2 -= 1;
            let g = p2[s2] as usize;
            if !used[g] { offspring[right] = g as u8; used[g] = true; if right == 0 { break; } right -= 1; break; }
        }
    }
    offspring
}

fn intelligent_mutation(perm: &mut Vec<u8>, dist: &[[u32; N]; N], flow: &[[u32; N]; N], rng: &mut impl Rng) {
    let mut max_prod = 0u64;
    let mut max_k = 0usize;
    for k in 0..N - 1 {
        let prod = flow[perm[k] as usize][perm[k + 1] as usize] as u64 * dist[k][k + 1] as u64;
        if prod > max_prod { max_prod = prod; max_k = k; }
    }
    let swap_pos = rng.gen_range(0..N);
    perm.swap(max_k + 1, swap_pos);
}

fn intra_cluster(cl: &Cluster, dist: &[[u32; N]; N], flow: &[[u32; N]; N], rng: &mut impl Rng) -> (Vec<Individual>, Individual) {
    let n = cl.members.len();
    let mut offspring = Vec::with_capacity(n);
    for _ in 0..n {
        let p1 = &cl.members[rng.gen_range(0..n)];
        let p2 = &cl.members[rng.gen_range(0..n)];
        let mut child_perm = novel_crossover(&p1.perm, &p2.perm);
        intelligent_mutation(&mut child_perm, dist, flow, rng);
        let cost = qap_cost(&child_perm, dist, flow);
        offspring.push(Individual { perm: child_perm, cost });
    }
    let mut combined = cl.members.clone();
    combined.extend(offspring);
    combined.sort_by_key(|i| i.cost);
    combined.truncate(n);
    let champ = combined[0].clone();
    (combined, champ)
}

fn inter_cluster(champs: &[Individual], dist: &[[u32; N]; N], flow: &[[u32; N]; N], rng: &mut impl Rng) -> Vec<Individual> {
    let n = champs.len();
    if n < 2 { return champs.to_vec(); }
    let mut children = Vec::with_capacity(n);
    for _ in 0..n {
        let a = rng.gen_range(0..n);
        let b = rng.gen_range(0..n);
        let mut child_perm = novel_crossover(&champs[a].perm, &champs[b].perm);
        intelligent_mutation(&mut child_perm, dist, flow, rng);
        let cost = qap_cost(&child_perm, dist, flow);
        children.push(Individual { perm: child_perm, cost });
    }
    let mut combined = champs.to_vec();
    combined.extend(children);
    combined.sort_by_key(|i| i.cost);
    combined.truncate(n);
    combined
}

struct RunResult { fitness_history: Vec<f64>, stagnation_points: Vec<usize>, best: u64 }

fn run_once(
    dist: &[[u32; N]; N],
    flow: &[[u32; N]; N],
    max_gen: usize,
    stag_limit: usize,
    rng: &mut impl Rng,
) -> RunResult {
    let mut pop: Vec<Individual> = (0..POPULATION_SIZE)
        .map(|_| { let p = random_perm(rng); let c = qap_cost(&p, dist, flow); Individual { perm: p, cost: c } })
        .collect();
    pop.sort_by_key(|i| i.cost);

    let mut best_ever = pop[0].cost;
    let mut fitness_history = vec![best_ever as f64];
    let mut stagnation_points = Vec::new();
    let mut stagnation = 0usize;
    let mut cluster_radius = CLUSTER_RADIUS;

    for gen in 1..=MAX_GENERATIONS {
        let elites: Vec<Individual> = pop.iter().take(2).cloned().collect();
        let clusters = build_clusters(&pop, cluster_radius);
        let nc = clusters.len();

        let mut new_pop = Vec::with_capacity(POPULATION_SIZE);
        let mut champs = Vec::new();
        for cl in &clusters {
            let (members, champ) = intra_cluster(cl, dist, flow, rng);
            new_pop.extend(members);
            champs.push(champ);
        }
        let evolved = inter_cluster(&champs, dist, flow, rng);
        new_pop.extend(evolved);
        new_pop.extend(elites);
        for _ in 0..4 {
            let p = random_perm(rng);
            let c = qap_cost(&p, dist, flow);
            new_pop.push(Individual { perm: p, cost: c });
        }
        new_pop.sort_by_key(|i| i.cost);
        new_pop.truncate(POPULATION_SIZE);
        pop = new_pop;

        if pop[0].cost < best_ever {
            best_ever = pop[0].cost;
            stagnation = 0;
        } else {
            stagnation += 1;
            if stagnation == 1 { stagnation_points.push(gen); }
        }
        fitness_history.push(best_ever as f64);

        if nc < 3 { cluster_radius = cluster_radius.saturating_sub(1).max(1); }
        else if nc > 20 { cluster_radius += 1; }

        if stagnation >= stag_limit {
            break;
        }
        if gen % 200 == 0 { println!("    Gen {:4} | Best: {} | Clusters: {}", gen, best_ever, nc); }
    }
    RunResult { fitness_history, stagnation_points, best: best_ever }
}

fn plot_convergence(results: &[RunResult], filename: &str, title: &str) {
    let histories: Vec<Vec<f64>> = results
        .iter()
        .map(|r| r.fitness_history.clone())
        .collect();
    benchmark_common::plots::plot_convergence_dual(
        &histories,
        filename,
        title,
        OPTIMAL as f64,
        "Cost",
        benchmark_common::plots::y_span::QAP,
    );
}

fn plot_stagnation(results: &[RunResult], filename: &str, title: &str) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();
    root.titled(title, ("monospace", 22).into_font()).ok();
    let mut data: Vec<(usize, usize)> = Vec::new();
    for (run, r) in results.iter().enumerate() {
        for &g in &r.stagnation_points { data.push((g, run)); }
    }
    if data.is_empty() { return; }
    let max_gen = data.iter().map(|(g, _)| *g).max().unwrap_or(1);
    let mut chart = ChartBuilder::on(&root).margin(20).x_label_area_size(80).y_label_area_size(100)
        .build_cartesian_2d(0usize..max_gen, 0usize..results.len()).unwrap();
    chart.configure_mesh().label_style(("monospace", 14).into_font())
        .x_desc("Generation").y_desc("Run").draw().ok();
    chart.draw_series(data.iter().map(|(g, r)| Circle::new((*g, *r), 4, RED.filled()))).unwrap();
    root.present().unwrap();
    println!("Saved: {}", filename);
}

fn main() {
    let runs_n = benchmark_common::paper_runs(RUNS);
    let max_gen = benchmark_common::paper_max_generations(MAX_GENERATIONS);
    let stag = benchmark_common::paper_stagnation_limit(STAGNATION_LIMIT);
    benchmark_common::print_paper_config(runs_n, max_gen, stag);

    println!("\n=== Simple Peircean GA for QAP (Paper Operators, No Triadic) ===");
    println!("Paper: Alfaifi & Daadaa (2022) | Peircean clustering framework");
    println!("Instance: Had12 (12x12) | Optimal: {} | Runs: {}", OPTIMAL, runs_n);
    println!("Pop:600 | Novel Crossover | Intelligent Mutation | Cluster+Inter");
    println!("================================================================\n");

    let dist = had12_dist();
    let flow = had12_flow();
    let mut all: Vec<RunResult> = Vec::new();
    let mut bests: Vec<u64> = Vec::new();

    let mut gens_to_opt: Vec<Option<usize>> = Vec::new();
    let mut gens_executed: Vec<usize> = Vec::new();

    for run in 0..runs_n {
        let mut rng = rand::thread_rng();
        let r = run_once(&dist, &flow, max_gen, stag, &mut rng);
        let gen_opt = benchmark_common::scan_gen_to_optimal(
            &r.fitness_history,
            OPTIMAL as f64,
            OPTIMAL_EPS,
        );
        let gens_run = benchmark_common::generations_executed(&r.fitness_history);
        let gen_str = gen_opt
            .map(|g| g.to_string())
            .unwrap_or_else(|| "—".to_string());
        println!(
            "  Run {:2}/{} | Best: {} | Gen@ε-opt: {} | Gens run: {}",
            run + 1,
            runs_n,
            r.best,
            gen_str,
            gens_run
        );
        bests.push(r.best);
        all.push(r);
        gens_to_opt.push(gen_opt);
        gens_executed.push(gens_run);
    }

    let mean = bests.iter().map(|&b| b as f64).sum::<f64>() / bests.len() as f64;
    let min = *bests.iter().min().unwrap();
    let max = *bests.iter().max().unwrap();
    let std_dev = (bests.iter().map(|&b| (b as f64 - mean).powi(2)).sum::<f64>() / bests.len() as f64).sqrt();

    println!("\n================================================================");
    println!("SIMPLE PEIRCEAN GA (NO TRIADIC) QAP — {} Runs", runs_n);
    println!("================================================================");
    println!("Optimal:    {}", OPTIMAL);
    println!("Best:       {}", min);
    println!("Worst:      {}", max);
    println!("Mean:       {:.2}", mean);
    println!("Std Dev:    {:.2}", std_dev);
    println!("Paper GA:   best=1652 (APD=0%)");
    println!("================================================================\n");

    benchmark_common::print_convergence_speed_summary(
        OPTIMAL as f64,
        OPTIMAL_EPS,
        &gens_to_opt,
        &gens_executed,
        max_gen,
        "Alfaifi & Daadaa (2022) Had12 QAP",
    );

    plot_convergence(&all, "simple_peirce_qap_paper_convergence.png",
        "Simple Peircean GA QAP — Had12 Convergence");
    plot_stagnation(&all, "simple_peirce_qap_paper_stagnation.png",
        "Simple Peircean GA QAP — Had12 Stagnation");
}
