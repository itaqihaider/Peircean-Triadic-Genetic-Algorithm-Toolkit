use benchmark_common::{
    merge_best, paper_max_generations, paper_runs, paper_stagnation_limit, pick_promoted_indices,
    phase2_generations, print_paper_config, track_gen_to_optimal, LimitRunMode,
};

const DEFAULT_MAX_GEN: usize = 2000;
const DEFAULT_STAG: usize = 500;
const DEFAULT_RUNS: usize = 20;
use rand::seq::SliceRandom;
use rand::Rng;
use triadic_rust::data_types::t_f32::TF32;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::t_enum::Degree;

use crate::plots::GraphRun;

pub const N: usize = 12;
pub const POPULATION_SIZE: usize = 600;
pub const CLUSTER_RADIUS: usize = 4;
pub const OPTIMAL: f64 = 1652.0;
pub const OPTIMAL_EPS: f64 = 0.5;

const EXCELLENT_FITNESS: f32 = 1700.0;
const GOOD_FITNESS: f32 = 1900.0;
const POOR_FITNESS: f32 = 2200.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QapVariant {
    ClassicalSteadyState,
    PeirceanCluster,
}

#[derive(Clone, Debug, PartialEq)]
enum PoolCategory {
    True,
    Limit,
    False,
}

#[derive(Clone)]
struct Individual {
    perm: Vec<u8>,
    cost: u64,
    fitness: TF32,
    category: PoolCategory,
}

impl Individual {
    fn new(perm: Vec<u8>, cost: u64) -> Self {
        let cf = cost as f32;
        let degree = if cf < EXCELLENT_FITNESS {
            Degree::T
        } else if cf < GOOD_FITNESS {
            Degree::L
        } else {
            Degree::F
        };
        Individual {
            perm,
            cost,
            fitness: TF32::new(cf, Triadic::new(degree)),
            category: PoolCategory::Limit,
        }
    }

    fn classify(&mut self, best_fit: f32, worst_fit: f32) {
        let val = self.cost as f32;
        let deg = self.fitness.get_degree().get_value();
        if val < EXCELLENT_FITNESS {
            self.category = PoolCategory::True;
            return;
        }
        if val > POOR_FITNESS {
            self.category = PoolCategory::False;
            return;
        }
        let range = worst_fit - best_fit;
        if range < 1e-3 {
            self.category = match deg {
                Degree::T => PoolCategory::True,
                Degree::L => PoolCategory::Limit,
                Degree::F => PoolCategory::False,
            };
            return;
        }
        let pct = (val - best_fit) / range;
        if pct < 0.3 {
            self.category = match deg {
                Degree::F => PoolCategory::Limit,
                _ => PoolCategory::True,
            };
        } else if pct < 0.7 {
            self.category = match deg {
                Degree::F => PoolCategory::False,
                _ => PoolCategory::Limit,
            };
        } else {
            self.category = match deg {
                Degree::T => PoolCategory::Limit,
                _ => PoolCategory::False,
            };
        }
    }
}

struct Cluster {
    members: Vec<Individual>,
}

pub fn had12_dist() -> [[u32; N]; N] {
    [
        [0, 1, 2, 2, 3, 4, 4, 5, 3, 5, 6, 7],
        [1, 0, 1, 1, 2, 3, 3, 4, 2, 4, 5, 6],
        [2, 1, 0, 2, 1, 2, 2, 3, 1, 3, 4, 5],
        [2, 1, 2, 0, 1, 2, 2, 3, 3, 3, 4, 5],
        [3, 2, 1, 1, 0, 1, 1, 2, 2, 2, 3, 4],
        [4, 3, 2, 2, 1, 0, 2, 3, 3, 1, 2, 3],
        [4, 3, 2, 2, 1, 2, 0, 1, 3, 1, 2, 3],
        [5, 4, 3, 3, 2, 3, 1, 0, 4, 2, 1, 2],
        [3, 2, 1, 3, 2, 3, 3, 4, 0, 4, 5, 6],
        [5, 4, 3, 3, 2, 1, 1, 2, 4, 0, 1, 2],
        [6, 5, 4, 4, 3, 2, 2, 1, 5, 1, 0, 1],
        [7, 6, 5, 5, 4, 3, 3, 2, 6, 2, 1, 0],
    ]
}

pub fn had12_flow() -> [[u32; N]; N] {
    [
        [0, 3, 4, 6, 8, 5, 6, 6, 5, 1, 4, 6],
        [3, 0, 6, 3, 7, 9, 9, 2, 2, 7, 4, 7],
        [4, 6, 0, 2, 6, 4, 4, 4, 2, 6, 3, 6],
        [6, 3, 2, 0, 5, 5, 3, 3, 9, 4, 3, 6],
        [8, 7, 6, 5, 0, 4, 3, 4, 5, 7, 6, 7],
        [5, 9, 4, 5, 4, 0, 8, 5, 5, 5, 7, 5],
        [6, 9, 4, 3, 3, 8, 0, 6, 8, 4, 6, 7],
        [6, 2, 4, 3, 4, 5, 6, 0, 1, 5, 5, 3],
        [5, 2, 2, 9, 5, 5, 8, 1, 0, 4, 5, 2],
        [1, 7, 6, 4, 7, 5, 4, 5, 4, 0, 7, 7],
        [4, 4, 3, 3, 6, 7, 6, 5, 5, 7, 0, 9],
        [6, 7, 6, 6, 7, 5, 7, 3, 2, 7, 9, 0],
    ]
}

fn qap_cost(perm: &[u8], dist: &[[u32; N]; N], flow: &[[u32; N]; N]) -> u64 {
    let mut cost = 0u64;
    for i in 0..N {
        for j in 0..N {
            cost += flow[perm[i] as usize][perm[j] as usize] as u64 * dist[i][j] as u64;
        }
    }
    cost
}

fn random_perm(rng: &mut impl Rng) -> Vec<u8> {
    let mut p: Vec<u8> = (0..N as u8).collect();
    p.shuffle(rng);
    p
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
            let g = p1[s1] as usize;
            s1 += 1;
            if !used[g] {
                offspring[left] = g as u8;
                used[g] = true;
                left += 1;
                break;
            }
        }
        if left > right {
            break;
        }
        loop {
            if s2 == 0 {
                break;
            }
            s2 -= 1;
            let g = p2[s2] as usize;
            if !used[g] {
                offspring[right] = g as u8;
                used[g] = true;
                if right == 0 {
                    break;
                }
                right -= 1;
                break;
            }
        }
    }
    offspring
}

fn intelligent_mutation(perm: &mut Vec<u8>, dist: &[[u32; N]; N], flow: &[[u32; N]; N], rng: &mut impl Rng) {
    let mut max_prod = 0u64;
    let mut max_k = 0usize;
    for k in 0..N - 1 {
        let prod = flow[perm[k] as usize][perm[k + 1] as usize] as u64 * dist[k][k + 1] as u64;
        if prod > max_prod {
            max_prod = prod;
            max_k = k;
        }
    }
    let swap_pos = rng.gen_range(0..N);
    perm.swap(max_k + 1, swap_pos);
}

fn hamming(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b.iter()).filter(|(x, y)| x != y).count()
}

fn build_clusters(inds: &[Individual], radius: usize) -> Vec<Cluster> {
    let mut remaining = inds.to_vec();
    remaining.sort_by_key(|i| i.cost);
    let mut clusters = Vec::new();
    while !remaining.is_empty() {
        let center = remaining.remove(0);
        let mut members = vec![center.clone()];
        let mut rm = Vec::new();
        for (i, ind) in remaining.iter().enumerate() {
            if hamming(&center.perm, &ind.perm) <= radius {
                members.push(ind.clone());
                rm.push(i);
            }
        }
        for &i in rm.iter().rev() {
            remaining.remove(i);
        }
        clusters.push(Cluster { members });
    }
    clusters
}

fn stochastic_remainder_select(pop: &[Individual], rng: &mut impl Rng) -> Vec<usize> {
    let max_cost = pop.iter().map(|i| i.cost).max().unwrap();
    let fitnesses: Vec<f64> = pop
        .iter()
        .map(|i| (max_cost - i.cost + 1) as f64)
        .collect();
    let avg = fitnesses.iter().sum::<f64>() / fitnesses.len() as f64;
    let mut indices = Vec::with_capacity(pop.len());
    let mut fracs: Vec<(usize, f64)> = Vec::new();
    for (i, &fit) in fitnesses.iter().enumerate() {
        let ratio = fit / avg;
        let int_part = ratio.floor() as usize;
        let frac = ratio - int_part as f64;
        for _ in 0..int_part {
            indices.push(i);
        }
        fracs.push((i, frac));
    }
    fracs.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    while indices.len() < pop.len() {
        for &(i, frac) in &fracs {
            if rng.gen::<f64>() < frac {
                indices.push(i);
                if indices.len() >= pop.len() {
                    break;
                }
            }
        }
        if indices.len() < pop.len() / 2 {
            for &(i, _) in &fracs {
                indices.push(i);
                if indices.len() >= pop.len() {
                    break;
                }
            }
        }
    }
    indices.truncate(pop.len());
    indices.shuffle(rng);
    indices
}

fn intra_cluster(
    cl: &Cluster,
    dist: &[[u32; N]; N],
    flow: &[[u32; N]; N],
    pool_mr: f32,
    rng: &mut impl Rng,
) -> (Vec<Individual>, Individual) {
    let n = cl.members.len().max(1);
    let mut offspring = Vec::with_capacity(n);
    for _ in 0..n {
        let p1 = &cl.members[rng.gen_range(0..cl.members.len())];
        let p2 = &cl.members[rng.gen_range(0..cl.members.len())];
        let mut child_perm = novel_crossover(&p1.perm, &p2.perm);
        if rng.gen::<f32>() < pool_mr {
            let a = rng.gen_range(0..N);
            let b = rng.gen_range(0..N);
            child_perm.swap(a, b);
        }
        intelligent_mutation(&mut child_perm, dist, flow, rng);
        let cost = qap_cost(&child_perm, dist, flow);
        offspring.push(Individual::new(child_perm, cost));
    }
    let mut combined = cl.members.clone();
    combined.extend(offspring);
    combined.sort_by_key(|i| i.cost);
    combined.truncate(n);
    let champ = combined[0].clone();
    (combined, champ)
}

fn cross_pool_evolution(
    champs: &[Individual],
    dist: &[[u32; N]; N],
    flow: &[[u32; N]; N],
    rng: &mut impl Rng,
) -> Vec<Individual> {
    let n = champs.len();
    if n < 2 {
        return champs.to_vec();
    }
    let mut children = Vec::with_capacity(n);
    for _ in 0..n {
        let a = rng.gen_range(0..n);
        let b = rng.gen_range(0..n);
        let mut child_perm = novel_crossover(&champs[a].perm, &champs[b].perm);
        intelligent_mutation(&mut child_perm, dist, flow, rng);
        let cost = qap_cost(&child_perm, dist, flow);
        children.push(Individual::new(child_perm, cost));
    }
    let mut combined = champs.to_vec();
    combined.extend(children);
    combined.sort_by_key(|i| i.cost);
    combined.truncate(n);
    combined
}

fn true_pool_best(pop: &[Individual]) -> u64 {
    pop.iter()
        .filter(|i| i.category == PoolCategory::True)
        .map(|i| i.cost)
        .min()
        .unwrap_or_else(|| pop.first().map(|i| i.cost).unwrap_or(u64::MAX))
}

struct Phase1Out {
    history: Vec<f64>,
    stagnation_points: Vec<usize>,
    phase1_best: u64,
    limit_snapshot: Vec<Individual>,
    gens: usize,
    gen_to_optimal: Option<usize>,
}

fn run_phase1_classical(dist: &[[u32; N]; N], flow: &[[u32; N]; N], rng: &mut impl Rng) -> Phase1Out {
    let mut pop: Vec<Individual> = (0..POPULATION_SIZE)
        .map(|_| {
            let p = random_perm(rng);
            let c = qap_cost(&p, dist, flow);
            Individual::new(p, c)
        })
        .collect();
    pop.sort_by_key(|i| i.cost);

    let best_f = pop[0].cost as f32;
    let worst_f = pop.last().unwrap().cost as f32;
    for ind in &mut pop {
        ind.classify(best_f, worst_f);
    }

    let mut best_ever = pop[0].cost;
    let mut history = vec![best_ever as f64];
    let mut stagnation_points = Vec::new();
    let mut stagnation = 0usize;
    let mut gen_to_opt: Option<usize> = None;
    let max_gen = paper_max_generations(DEFAULT_MAX_GEN);
    let stag_lim = paper_stagnation_limit(DEFAULT_STAG);

    for gen in 1..=max_gen {
        let parent_indices = stochastic_remainder_select(&pop, rng);
        let mut i = 0;
        while i + 1 < parent_indices.len() {
            let p1_idx = parent_indices[i];
            let p2_idx = parent_indices[i + 1];
            i += 2;
            let mut child_perm = novel_crossover(&pop[p1_idx].perm, &pop[p2_idx].perm);
            intelligent_mutation(&mut child_perm, dist, flow, rng);
            let child_cost = qap_cost(&child_perm, dist, flow);
            if child_cost < pop[p1_idx].cost {
                pop[p1_idx] = Individual::new(child_perm, child_cost);
            }
        }

        pop.sort_by_key(|i| i.cost);
        let best_f = pop[0].cost as f32;
        let worst_f = pop.last().unwrap().cost as f32;
        for ind in &mut pop {
            ind.classify(best_f, worst_f);
        }

        if pop[0].cost < best_ever {
            best_ever = pop[0].cost;
            stagnation = 0;
        } else {
            stagnation += 1;
            if stagnation == 1 {
                stagnation_points.push(gen);
            }
        }
        track_gen_to_optimal(
            best_ever as f64,
            OPTIMAL,
            OPTIMAL_EPS,
            gen,
            &mut gen_to_opt,
        );
        history.push(best_ever as f64);

        if stagnation >= stag_lim {
            break;
        }
    }

    let phase1_best = true_pool_best(&pop);
    let limit_snapshot: Vec<Individual> = pop
        .iter()
        .filter(|i| i.category == PoolCategory::Limit)
        .cloned()
        .collect();
    let gens = history.len().saturating_sub(1);
    Phase1Out {
        history,
        stagnation_points,
        phase1_best,
        limit_snapshot,
        gens,
        gen_to_optimal: gen_to_opt,
    }
}

fn run_phase1_peircean(dist: &[[u32; N]; N], flow: &[[u32; N]; N], rng: &mut impl Rng) -> Phase1Out {
    let mut pop: Vec<Individual> = (0..POPULATION_SIZE)
        .map(|_| {
            let p = random_perm(rng);
            let c = qap_cost(&p, dist, flow);
            Individual::new(p, c)
        })
        .collect();
    pop.sort_by_key(|i| i.cost);

    let best_f = pop[0].cost as f32;
    let worst_f = pop.last().unwrap().cost as f32;
    for ind in &mut pop {
        ind.classify(best_f, worst_f);
    }

    let mut best_ever = pop[0].cost;
    let mut best_ind = pop[0].clone();
    let mut history = vec![best_ever as f64];
    let mut stagnation_points = Vec::new();
    let mut stagnation = 0usize;
    let mut cluster_radius = CLUSTER_RADIUS;
    let mut gen_to_opt: Option<usize> = None;
    let max_gen = paper_max_generations(DEFAULT_MAX_GEN);
    let stag_lim = paper_stagnation_limit(DEFAULT_STAG);

    for gen in 1..=max_gen {
        let true_pool: Vec<Individual> = pop
            .iter()
            .filter(|i| i.category == PoolCategory::True)
            .cloned()
            .collect();
        let limit_pool: Vec<Individual> = pop
            .iter()
            .filter(|i| i.category == PoolCategory::Limit)
            .cloned()
            .collect();
        let false_pool: Vec<Individual> = pop
            .iter()
            .filter(|i| i.category == PoolCategory::False)
            .cloned()
            .collect();

        let pools = [
            (&true_pool, 0.05f32),
            (&limit_pool, 0.15f32),
            (&false_pool, 0.60f32),
        ];

        let mut new_pop = Vec::with_capacity(POPULATION_SIZE);
        let mut all_champs = Vec::new();
        let mut total_clusters = 0usize;

        for (pool, pool_mr) in &pools {
            if pool.is_empty() {
                continue;
            }
            let clusters = build_clusters(pool, cluster_radius);
            total_clusters += clusters.len();
            for cl in &clusters {
                let (members, champ) = intra_cluster(cl, dist, flow, *pool_mr, rng);
                new_pop.extend(members);
                all_champs.push(champ);
            }
        }

        let evolved = cross_pool_evolution(&all_champs, dist, flow, rng);
        new_pop.extend(evolved);
        new_pop.push(best_ind.clone());
        for _ in 0..4 {
            let p = random_perm(rng);
            let c = qap_cost(&p, dist, flow);
            new_pop.push(Individual::new(p, c));
        }

        new_pop.sort_by_key(|i| i.cost);
        new_pop.truncate(POPULATION_SIZE);

        let best_f = new_pop[0].cost as f32;
        let worst_f = new_pop.last().unwrap().cost as f32;
        for ind in &mut new_pop {
            ind.classify(best_f, worst_f);
        }
        pop = new_pop;

        if pop[0].cost < best_ever {
            best_ever = pop[0].cost;
            best_ind = pop[0].clone();
            stagnation = 0;
        } else {
            stagnation += 1;
            if stagnation == 1 {
                stagnation_points.push(gen);
            }
        }
        track_gen_to_optimal(
            best_ever as f64,
            OPTIMAL,
            OPTIMAL_EPS,
            gen,
            &mut gen_to_opt,
        );
        history.push(best_ever as f64);

        if total_clusters < 3 {
            cluster_radius = cluster_radius.saturating_sub(1).max(1);
        } else if total_clusters > 20 {
            cluster_radius += 1;
        }

        if stagnation >= stag_lim {
            break;
        }
    }

    let phase1_best = true_pool_best(&pop);
    let limit_snapshot: Vec<Individual> = pop
        .iter()
        .filter(|i| i.category == PoolCategory::Limit)
        .cloned()
        .collect();
    let gens = history.len().saturating_sub(1);
    Phase1Out {
        history,
        stagnation_points,
        phase1_best,
        limit_snapshot,
        gens,
        gen_to_optimal: gen_to_opt,
    }
}

fn promote_limit(
    limit: &[Individual],
    mode: LimitRunMode,
    rng: &mut impl Rng,
) -> Vec<Individual> {
    match mode {
        LimitRunMode::Baseline | LimitRunMode::AllFalse => Vec::new(),
        LimitRunMode::AllTrue => limit
            .iter()
            .map(|ind| {
                let mut p = ind.clone();
                p.category = PoolCategory::True;
                p
            })
            .collect(),
        LimitRunMode::Split50_50 | LimitRunMode::Split80_20 => {
            let pct = mode.true_percent().unwrap();
            let picked = pick_promoted_indices(limit.len(), pct, rng);
            let set: std::collections::HashSet<usize> = picked.into_iter().collect();
            limit
                .iter()
                .enumerate()
                .filter_map(|(i, ind)| {
                    if set.contains(&i) {
                        let mut p = ind.clone();
                        p.category = PoolCategory::True;
                        Some(p)
                    } else {
                        None
                    }
                })
                .collect()
        }
    }
}

fn run_phase2_peircean(
    mut promoted: Vec<Individual>,
    dist: &[[u32; N]; N],
    flow: &[[u32; N]; N],
    phase1_best: u64,
    rng: &mut impl Rng,
) -> (u64, Vec<f64>) {
    if promoted.is_empty() {
        return (phase1_best, Vec::new());
    }
    let p2_gens = phase2_generations(paper_max_generations(DEFAULT_MAX_GEN));
    while promoted.len() < POPULATION_SIZE / 4 {
        let p = random_perm(rng);
        let c = qap_cost(&p, dist, flow);
        promoted.push(Individual::new(p, c));
    }

    let mut best = promoted.iter().map(|i| i.cost).min().unwrap_or(phase1_best);
    best = best.min(phase1_best);
    let mut history = Vec::new();
    let mut cluster_radius = CLUSTER_RADIUS;

    for gen in 1..=p2_gens {
        let clusters = build_clusters(&promoted, cluster_radius);
        let mut next = Vec::new();
        let mut champs = Vec::new();
        for cl in &clusters {
            let (members, champ) = intra_cluster(cl, dist, flow, 0.05, rng);
            next.extend(members);
            champs.push(champ);
        }
        next.extend(cross_pool_evolution(&champs, dist, flow, rng));
        next.sort_by_key(|i| i.cost);
        next.truncate(POPULATION_SIZE.max(next.len()));
        promoted = next;
        if let Some(b) = promoted.first() {
            if b.cost < best {
                best = b.cost;
            }
        }
        history.push(best as f64);
        if clusters.len() < 2 {
            cluster_radius = cluster_radius.saturating_sub(1).max(1);
        }
        let _ = gen;
    }
    (best, history)
}

fn run_phase2_classical(
    mut promoted: Vec<Individual>,
    dist: &[[u32; N]; N],
    flow: &[[u32; N]; N],
    phase1_best: u64,
    rng: &mut impl Rng,
) -> (u64, Vec<f64>) {
    if promoted.is_empty() {
        return (phase1_best, Vec::new());
    }
    let p2_gens = phase2_generations(paper_max_generations(DEFAULT_MAX_GEN));
    let stag_lim = paper_stagnation_limit(DEFAULT_STAG);
    while promoted.len() < POPULATION_SIZE / 4 {
        let p = random_perm(rng);
        let c = qap_cost(&p, dist, flow);
        promoted.push(Individual::new(p, c));
    }
    promoted.sort_by_key(|i| i.cost);

    let mut best = promoted[0].cost.min(phase1_best);
    let mut history = Vec::new();
    let mut stagnation = 0usize;

    for _gen in 1..=p2_gens {
        let parent_indices = stochastic_remainder_select(&promoted, rng);
        let mut i = 0;
        while i + 1 < parent_indices.len() {
            let p1 = parent_indices[i];
            let p2 = parent_indices[i + 1];
            i += 2;
            let mut child_perm = novel_crossover(&promoted[p1].perm, &promoted[p2].perm);
            intelligent_mutation(&mut child_perm, dist, flow, rng);
            let child_cost = qap_cost(&child_perm, dist, flow);
            if child_cost < promoted[p1].cost {
                promoted[p1] = Individual::new(child_perm, child_cost);
            }
        }
        promoted.sort_by_key(|i| i.cost);
        if promoted[0].cost < best {
            best = promoted[0].cost;
            stagnation = 0;
        } else {
            stagnation += 1;
            if stagnation >= stag_lim {
                break;
            }
        }
        history.push(best as f64);
    }
    (best, history)
}

pub fn run_single(
    variant: QapVariant,
    mode: LimitRunMode,
    dist: &[[u32; N]; N],
    flow: &[[u32; N]; N],
    rng: &mut impl Rng,
) -> (GraphRun, f64, Option<usize>) {
    let p1 = match variant {
        QapVariant::ClassicalSteadyState => run_phase1_classical(dist, flow, rng),
        QapVariant::PeirceanCluster => run_phase1_peircean(dist, flow, rng),
    };

    let phase1_best = p1.phase1_best as f64;
    let mut history = p1.history.clone();
    let stagnation_points = p1.stagnation_points.clone();

    let (final_best, p2_hist) = if mode == LimitRunMode::Baseline {
        (phase1_best, Vec::new())
    } else if mode.runs_phase2() {
        let promoted = promote_limit(&p1.limit_snapshot, mode, rng);
        let (p2_best, p2h) = match variant {
            QapVariant::ClassicalSteadyState => {
                run_phase2_classical(promoted, dist, flow, p1.phase1_best, rng)
            }
            QapVariant::PeirceanCluster => {
                run_phase2_peircean(promoted, dist, flow, p1.phase1_best, rng)
            }
        };
        let fb = merge_best(phase1_best, Some(p2_best as f64));
        (fb, p2h)
    } else {

        (phase1_best, Vec::new())
    };

    for v in p2_hist {
        history.push(v);
    }

    let gen_to_opt = benchmark_common::scan_gen_to_optimal(&history, OPTIMAL, OPTIMAL_EPS);

    let gr = GraphRun {
        fitness_history: history,
        stagnation_points,
    };
    (gr, final_best, gen_to_opt)
}

pub fn run_all_modes(
    variant: QapVariant,
    file_prefix: &str,
    algo_title: &str,
) {
    use benchmark_common::print_mode_summary;
    use crate::plots::{plot_convergence_qap, plot_stagnation};

    let dist = had12_dist();
    let flow = had12_flow();

    let runs_n = paper_runs(DEFAULT_RUNS);
    let max_gen = paper_max_generations(DEFAULT_MAX_GEN);
    let stag = paper_stagnation_limit(DEFAULT_STAG);

    let modes = benchmark_common::modes_for_run();
    println!(
        "\n=== {} — Had12 QAP ({} LIMIT mode(s)) ===",
        algo_title,
        modes.len()
    );
    println!("Runs: {} | Optimal: {:.0}", runs_n, OPTIMAL);
    print_paper_config(runs_n, max_gen, stag);
    benchmark_common::print_modes_banner(&modes);
    println!();

    for mode in modes {
        let mut runs: Vec<GraphRun> = Vec::new();
        let mut bests = Vec::new();
        let mut gens_to_opt: Vec<Option<usize>> = Vec::new();
        let mut gens_executed: Vec<usize> = Vec::new();

        for run in 0..runs_n {
            let mut rng = rand::thread_rng();
            let (gr, best, gen_opt) = run_single(variant, mode, &dist, &flow, &mut rng);
            let gens_run = benchmark_common::generations_executed(&gr.fitness_history);
            let gen_str = gen_opt
                .map(|g| g.to_string())
                .unwrap_or_else(|| "—".to_string());
            println!(
                "  [{}] Run {:2}/{} | Best: {:.0} | Gen@ε-opt: {} | Gens run: {}",
                mode.slug(),
                run + 1,
                runs_n,
                best,
                gen_str,
                gens_run
            );
            runs.push(gr);
            bests.push(best);
            gens_to_opt.push(gen_opt);
            gens_executed.push(gens_run);
        }

        print_mode_summary(mode, OPTIMAL, &bests);
        benchmark_common::print_convergence_speed_summary(
            OPTIMAL,
            OPTIMAL_EPS,
            &gens_to_opt,
            &gens_executed,
            max_gen,
            "Alfaifi & Daadaa (2022) Had12 QAP",
        );

        let conv_name = format!("{}_{}_convergence.png", file_prefix, mode.slug());
        let stag_name = format!("{}_{}_stagnation.png", file_prefix, mode.slug());
        let conv_title = format!("{} — {} — Convergence", algo_title, mode.title());
        let stag_title = format!("{} — {} — Stagnation", algo_title, mode.title());

        plot_convergence_qap(&runs, &conv_name, &conv_title, OPTIMAL);
        plot_stagnation(&runs, &stag_name, &stag_title);
    }
}
