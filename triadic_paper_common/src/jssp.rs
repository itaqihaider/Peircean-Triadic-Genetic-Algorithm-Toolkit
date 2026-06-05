use benchmark_common::{
    merge_best, paper_max_generations, paper_runs, paper_stagnation_limit, pick_promoted_indices,
    phase2_generations, print_paper_config, track_gen_to_optimal, LimitRunMode,
};

const DEFAULT_MAX_GEN: usize = 100_000;
const DEFAULT_STAG: usize = 10_000;
const DEFAULT_RUNS: usize = 20;
use rand::seq::SliceRandom;
use rand::Rng;
use triadic_rust::data_types::t_f32::TF32;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::t_enum::Degree;

use crate::plots::GraphRun;

pub const NUM_JOBS: usize = 15;
pub const NUM_MACHINES: usize = 10;
pub const NUM_OPS: usize = NUM_JOBS * NUM_MACHINES;
pub const POPULATION_SIZE: usize = 100;
pub const CROSSOVER_RATE: f32 = 0.75;
pub const MUTATION_RATE: f32 = 0.15;
pub const MUTATION_REPS: usize = 4;
pub const NEIGHBORHOOD_PCT: f32 = 0.10;
pub const TOURNAMENT_SIZE: usize = 2;
pub const CLUSTER_RADIUS: usize = 15;
pub const OPTIMAL: f64 = 1046.0;
pub const OPTIMAL_EPS: f64 = 0.5;

const EXCELLENT_FITNESS: f32 = 1080.0;
const GOOD_FITNESS: f32 = 1150.0;
const POOR_FITNESS: f32 = 1300.0;

pub type JobData = [[(usize, u32); NUM_MACHINES]; NUM_JOBS];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsspVariant {
    ClassicalTournament,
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
    chromosome: Vec<u8>,
    fitness: TF32,
    category: PoolCategory,
}

impl Individual {
    fn new(chromosome: Vec<u8>, ms: u32) -> Self {
        let degree = if (ms as f32) < EXCELLENT_FITNESS {
            Degree::T
        } else if (ms as f32) < GOOD_FITNESS {
            Degree::L
        } else {
            Degree::F
        };
        Individual {
            chromosome,
            fitness: TF32::new(ms as f32, Triadic::new(degree)),
            category: PoolCategory::Limit,
        }
    }

    fn get_ms(&self) -> u32 {
        self.fitness.get_value() as u32
    }

    fn classify(&mut self, best_fit: f32, worst_fit: f32) {
        let val = self.fitness.get_value();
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

pub fn la21() -> JobData {
    benchmark_common::jssp_la21::la21_data()
}

pub fn compute_makespan(chromosome: &[u8], data: &JobData) -> u32 {
    let mut op_count = [0usize; NUM_JOBS];
    let mut machine_time = [0u32; NUM_MACHINES];
    let mut job_time = [0u32; NUM_JOBS];
    for &gene in chromosome {
        let job = gene as usize;
        let op_idx = op_count[job];
        let (machine, duration) = data[job][op_idx];
        let start = machine_time[machine].max(job_time[job]);
        let end = start + duration;
        machine_time[machine] = end;
        job_time[job] = end;
        op_count[job] += 1;
    }
    *machine_time.iter().max().unwrap()
}

fn random_chromosome(rng: &mut impl Rng) -> Vec<u8> {
    let mut chrom: Vec<u8> = Vec::with_capacity(NUM_OPS);
    for job in 0..NUM_JOBS {
        for _ in 0..NUM_MACHINES {
            chrom.push(job as u8);
        }
    }
    chrom.shuffle(rng);
    chrom
}

fn hamming(a: &[u8], b: &[u8]) -> usize {
    a.iter().zip(b.iter()).filter(|(x, y)| x != y).count()
}

fn build_clusters(inds: &[Individual], radius: usize) -> Vec<Cluster> {
    let mut remaining = inds.to_vec();
    remaining.sort_by(|a, b| {
        a.fitness
            .get_value()
            .partial_cmp(&b.fitness.get_value())
            .unwrap()
    });
    let mut clusters = Vec::new();
    while !remaining.is_empty() {
        let center = remaining.remove(0);
        let mut members = vec![center.clone()];
        let mut rm = Vec::new();
        for (i, ind) in remaining.iter().enumerate() {
            if hamming(&center.chromosome, &ind.chromosome) <= radius {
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

fn pox_crossover(p1: &Individual, p2: &Individual, rng: &mut impl Rng) -> Individual {
    let n1 = rng.gen_range(1..NUM_JOBS);
    let mut jobs: Vec<usize> = (0..NUM_JOBS).collect();
    jobs.shuffle(rng);
    let set1: Vec<usize> = jobs[..n1].to_vec();
    let in_set1 = |j: u8| set1.contains(&(j as usize));
    let mut child = vec![255u8; NUM_OPS];
    for (i, &g) in p1.chromosome.iter().enumerate() {
        if in_set1(g) {
            child[i] = g;
        }
    }
    let mut idx = 0;
    for &g in &p2.chromosome {
        if !in_set1(g) {
            while idx < NUM_OPS && child[idx] != 255 {
                idx += 1;
            }
            if idx < NUM_OPS {
                child[idx] = g;
            }
        }
    }
    Individual {
        chromosome: child,
        fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
        category: PoolCategory::Limit,
    }
}

fn neighborhood_mutation(ind: &mut Individual, data: &JobData, mr: f32, rng: &mut impl Rng) {
    if rng.gen::<f32>() >= mr {
        return;
    }
    let window = ((NUM_OPS as f32) * NEIGHBORHOOD_PCT) as usize;
    let window = window.max(2);
    for _ in 0..MUTATION_REPS {
        let start = rng.gen_range(0..NUM_OPS.saturating_sub(window));
        let end = (start + window).min(NUM_OPS);
        let mut new_chrom = ind.chromosome.clone();
        new_chrom[start..end].shuffle(rng);
        let new_ms = compute_makespan(&new_chrom, data);
        if new_ms < ind.get_ms() {
            let degree = if (new_ms as f32) < EXCELLENT_FITNESS {
                Degree::T
            } else if (new_ms as f32) < GOOD_FITNESS {
                Degree::L
            } else {
                Degree::F
            };
            ind.chromosome = new_chrom;
            ind.fitness = TF32::new(new_ms as f32, Triadic::new(degree));
        }
    }
}

fn tournament_select<'a>(pop: &'a [Individual], rng: &mut impl Rng) -> &'a Individual {
    let mut best = rng.gen_range(0..pop.len());
    for _ in 1..TOURNAMENT_SIZE {
        let idx = rng.gen_range(0..pop.len());
        if pop[idx].fitness.get_value() < pop[best].fitness.get_value() {
            best = idx;
        }
    }
    &pop[best]
}

fn true_pool_best_ms(pop: &[Individual]) -> u32 {
    pop.iter()
        .filter(|i| i.category == PoolCategory::True)
        .map(|i| i.get_ms())
        .min()
        .unwrap_or_else(|| pop.first().map(|i| i.get_ms()).unwrap_or(u32::MAX))
}

struct Phase1Out {
    history: Vec<f64>,
    stagnation_points: Vec<usize>,
    phase1_best: u32,
    limit_snapshot: Vec<Individual>,
    gen_to_optimal: Option<usize>,
}

fn run_phase1_classical(data: &JobData, rng: &mut impl Rng) -> Phase1Out {
    let mut pop: Vec<Individual> = (0..POPULATION_SIZE)
        .map(|_| {
            let c = random_chromosome(rng);
            let ms = compute_makespan(&c, data);
            Individual::new(c, ms)
        })
        .collect();
    pop.sort_by(|a, b| {
        a.fitness
            .get_value()
            .partial_cmp(&b.fitness.get_value())
            .unwrap()
    });

    let best_f = pop[0].fitness.get_value();
    let worst_f = pop.last().unwrap().fitness.get_value();
    for ind in &mut pop {
        ind.classify(best_f, worst_f);
    }

    let mut best_ever = pop[0].get_ms();
    let mut history = vec![best_ever as f64];
    let mut stagnation_points = Vec::new();
    let mut stagnation = 0usize;
    let mut gen_to_opt: Option<usize> = None;
    let max_gen = paper_max_generations(DEFAULT_MAX_GEN);
    let stag_lim = paper_stagnation_limit(DEFAULT_STAG);

    for gen in 1..=max_gen {
        let all: Vec<Individual> = pop.iter().cloned().collect();
        let mut new_pop: Vec<Individual> = Vec::with_capacity(POPULATION_SIZE);

        while new_pop.len() < POPULATION_SIZE {
            let p1 = tournament_select(&all, rng);
            let p2 = tournament_select(&all, rng);
            if rng.gen::<f32>() < CROSSOVER_RATE {
                let mut c1 = pox_crossover(p1, p2, rng);
                let ms1 = compute_makespan(&c1.chromosome, data);
                c1 = Individual::new(c1.chromosome, ms1);
                neighborhood_mutation(&mut c1, data, MUTATION_RATE, rng);
                let mut c2 = pox_crossover(p2, p1, rng);
                let ms2 = compute_makespan(&c2.chromosome, data);
                c2 = Individual::new(c2.chromosome, ms2);
                neighborhood_mutation(&mut c2, data, MUTATION_RATE, rng);
                new_pop.push(c1);
                if new_pop.len() < POPULATION_SIZE {
                    new_pop.push(c2);
                }
            } else {
                let mut c = p1.clone();
                neighborhood_mutation(&mut c, data, MUTATION_RATE, rng);
                new_pop.push(c);
            }
        }

        let mut elite: Vec<Individual> = all;
        elite.sort_by(|a, b| {
            a.fitness
                .get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        elite.truncate(2);
        new_pop.extend(elite);
        new_pop.sort_by(|a, b| {
            a.fitness
                .get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        new_pop.truncate(POPULATION_SIZE);

        let best_f = new_pop[0].fitness.get_value();
        let worst_f = new_pop.last().unwrap().fitness.get_value();
        for ind in &mut new_pop {
            ind.classify(best_f, worst_f);
        }
        pop = new_pop;

        if pop[0].get_ms() < best_ever {
            best_ever = pop[0].get_ms();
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

    let phase1_best = true_pool_best_ms(&pop);
    let limit_snapshot: Vec<Individual> = pop
        .iter()
        .filter(|i| i.category == PoolCategory::Limit)
        .cloned()
        .collect();
    Phase1Out {
        history,
        stagnation_points,
        phase1_best,
        limit_snapshot,
        gen_to_optimal: gen_to_opt,
    }
}

fn intra_cluster(
    cl: &Cluster,
    data: &JobData,
    mr: f32,
    rng: &mut impl Rng,
) -> (Vec<Individual>, Individual) {
    let n = cl.members.len().max(1);
    let mut offspring = Vec::with_capacity(n);
    for _ in 0..n {
        let p1 = &cl.members[rng.gen_range(0..cl.members.len())];
        let p2 = &cl.members[rng.gen_range(0..cl.members.len())];
        let mut child = if rng.gen::<f32>() < CROSSOVER_RATE {
            pox_crossover(p1, p2, rng)
        } else {
            p1.clone()
        };
        let ms = compute_makespan(&child.chromosome, data);
        child = Individual::new(child.chromosome, ms);
        neighborhood_mutation(&mut child, data, mr, rng);
        offspring.push(child);
    }
    offspring.sort_by(|a, b| {
        a.fitness
            .get_value()
            .partial_cmp(&b.fitness.get_value())
            .unwrap()
    });
    offspring.truncate(n);
    let champ = offspring[0].clone();
    (offspring, champ)
}

fn cross_pool_evolution(
    champs: &[Individual],
    data: &JobData,
    mr: f32,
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
        let mut child = if rng.gen::<f32>() < CROSSOVER_RATE {
            pox_crossover(&champs[a], &champs[b], rng)
        } else {
            champs[a].clone()
        };
        let ms = compute_makespan(&child.chromosome, data);
        child = Individual::new(child.chromosome, ms);
        neighborhood_mutation(&mut child, data, mr, rng);
        children.push(child);
    }
    let mut combined = champs.to_vec();
    combined.extend(children);
    combined.sort_by(|a, b| {
        a.fitness
            .get_value()
            .partial_cmp(&b.fitness.get_value())
            .unwrap()
    });
    combined.truncate(n);
    combined
}

fn run_phase1_peircean(data: &JobData, rng: &mut impl Rng) -> Phase1Out {
    let mut pop: Vec<Individual> = (0..POPULATION_SIZE)
        .map(|_| {
            let c = random_chromosome(rng);
            let ms = compute_makespan(&c, data);
            Individual::new(c, ms)
        })
        .collect();
    pop.sort_by(|a, b| {
        a.fitness
            .get_value()
            .partial_cmp(&b.fitness.get_value())
            .unwrap()
    });

    let best_f = pop[0].fitness.get_value();
    let worst_f = pop.last().unwrap().fitness.get_value();
    for ind in &mut pop {
        ind.classify(best_f, worst_f);
    }

    let mut best_ever = pop[0].get_ms();
    let mut best_ind = pop[0].clone();
    let mut history = vec![best_ever as f64];
    let mut stagnation_points = Vec::new();
    let mut stagnation = 0usize;
    let mut cluster_radius = CLUSTER_RADIUS;
    let mut gen_to_opt: Option<usize> = None;
    let max_gen = paper_max_generations(DEFAULT_MAX_GEN);
    let stag_lim = paper_stagnation_limit(DEFAULT_STAG);

    for gen in 1..=max_gen {
        let mutation_rate = if gen <= 1000 {
            MUTATION_RATE
        } else {
            0.05
        };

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
            (&limit_pool, mutation_rate),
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
                let (members, champ) = intra_cluster(cl, data, *pool_mr, rng);
                new_pop.extend(members);
                all_champs.push(champ);
            }
        }

        let evolved = cross_pool_evolution(&all_champs, data, mutation_rate, rng);
        new_pop.extend(evolved);
        new_pop.push(best_ind.clone());
        for _ in 0..2 {
            let c = random_chromosome(rng);
            let ms = compute_makespan(&c, data);
            new_pop.push(Individual::new(c, ms));
        }

        new_pop.sort_by(|a, b| {
            a.fitness
                .get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        new_pop.truncate(POPULATION_SIZE);

        let best_f = new_pop[0].fitness.get_value();
        let worst_f = new_pop.last().unwrap().fitness.get_value();
        for ind in &mut new_pop {
            ind.classify(best_f, worst_f);
        }
        pop = new_pop;

        if pop[0].get_ms() < best_ever {
            best_ever = pop[0].get_ms();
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

    let phase1_best = true_pool_best_ms(&pop);
    let limit_snapshot: Vec<Individual> = pop
        .iter()
        .filter(|i| i.category == PoolCategory::Limit)
        .cloned()
        .collect();
    Phase1Out {
        history,
        stagnation_points,
        phase1_best,
        limit_snapshot,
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

fn run_phase2_classical(
    mut promoted: Vec<Individual>,
    data: &JobData,
    phase1_best: u32,
    rng: &mut impl Rng,
) -> (u32, Vec<f64>) {
    if promoted.is_empty() {
        return (phase1_best, Vec::new());
    }
    let p2_gens = phase2_generations(paper_max_generations(DEFAULT_MAX_GEN));
    let stag_lim = paper_stagnation_limit(DEFAULT_STAG);
    while promoted.len() < POPULATION_SIZE / 4 {
        let c = random_chromosome(rng);
        let ms = compute_makespan(&c, data);
        promoted.push(Individual::new(c, ms));
    }
    promoted.sort_by(|a, b| {
        a.fitness
            .get_value()
            .partial_cmp(&b.fitness.get_value())
            .unwrap()
    });

    let mut best = promoted[0].get_ms().min(phase1_best);
    let mut history = Vec::new();
    let mut stagnation = 0usize;

    for _ in 1..=p2_gens {
        let all = promoted.clone();
        let mut new_pop = Vec::with_capacity(POPULATION_SIZE);
        while new_pop.len() < POPULATION_SIZE {
            let p1 = tournament_select(&all, rng);
            let p2 = tournament_select(&all, rng);
            if rng.gen::<f32>() < CROSSOVER_RATE {
                let mut c1 = pox_crossover(p1, p2, rng);
                let ms1 = compute_makespan(&c1.chromosome, data);
                c1 = Individual::new(c1.chromosome, ms1);
                neighborhood_mutation(&mut c1, data, MUTATION_RATE, rng);
                new_pop.push(c1);
            } else {
                let mut c = p1.clone();
                neighborhood_mutation(&mut c, data, MUTATION_RATE, rng);
                new_pop.push(c);
            }
        }
        promoted = new_pop;
        promoted.sort_by(|a, b| {
            a.fitness
                .get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        promoted.truncate(POPULATION_SIZE);
        if promoted[0].get_ms() < best {
            best = promoted[0].get_ms();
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

fn run_phase2_peircean(
    mut promoted: Vec<Individual>,
    data: &JobData,
    phase1_best: u32,
    rng: &mut impl Rng,
) -> (u32, Vec<f64>) {
    if promoted.is_empty() {
        return (phase1_best, Vec::new());
    }
    let p2_gens = phase2_generations(paper_max_generations(DEFAULT_MAX_GEN));
    while promoted.len() < POPULATION_SIZE / 4 {
        let c = random_chromosome(rng);
        let ms = compute_makespan(&c, data);
        promoted.push(Individual::new(c, ms));
    }

    let mut best = promoted
        .iter()
        .map(|i| i.get_ms())
        .min()
        .unwrap_or(phase1_best)
        .min(phase1_best);
    let mut history = Vec::new();
    let mut cluster_radius = CLUSTER_RADIUS;

    for _ in 1..=p2_gens {
        let clusters = build_clusters(&promoted, cluster_radius);
        let mut next = Vec::new();
        let mut champs = Vec::new();
        for cl in &clusters {
            let (members, champ) = intra_cluster(cl, data, 0.05, rng);
            next.extend(members);
            champs.push(champ);
        }
        next.extend(cross_pool_evolution(&champs, data, 0.05, rng));
        next.sort_by(|a, b| {
            a.fitness
                .get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        next.truncate(POPULATION_SIZE.max(next.len()));
        promoted = next;
        if let Some(b) = promoted.first() {
            if b.get_ms() < best {
                best = b.get_ms();
            }
        }
        history.push(best as f64);
        if clusters.len() < 2 {
            cluster_radius = cluster_radius.saturating_sub(1).max(1);
        }
    }
    (best, history)
}

pub fn run_single(
    variant: JsspVariant,
    mode: LimitRunMode,
    data: &JobData,
    rng: &mut impl Rng,
) -> (GraphRun, f64, Option<usize>) {
    let p1 = match variant {
        JsspVariant::ClassicalTournament => run_phase1_classical(data, rng),
        JsspVariant::PeirceanCluster => run_phase1_peircean(data, rng),
    };

    let phase1_best = p1.phase1_best as f64;
    let mut history = p1.history.clone();
    let stagnation_points = p1.stagnation_points.clone();

    let final_best = if mode == LimitRunMode::Baseline {
        phase1_best
    } else if mode.runs_phase2() {
        let promoted = promote_limit(&p1.limit_snapshot, mode, rng);
        let (p2_best, p2h) = match variant {
            JsspVariant::ClassicalTournament => {
                run_phase2_classical(promoted, data, p1.phase1_best, rng)
            }
            JsspVariant::PeirceanCluster => run_phase2_peircean(promoted, data, p1.phase1_best, rng),
        };
        for v in p2h {
            history.push(v);
        }
        merge_best(phase1_best, Some(p2_best as f64))
    } else {
        phase1_best
    };

    let gen_to_opt = benchmark_common::scan_gen_to_optimal(&history, OPTIMAL, OPTIMAL_EPS);

    (
        GraphRun {
            fitness_history: history,
            stagnation_points,
        },
        final_best,
        gen_to_opt,
    )
}

pub fn run_all_modes(variant: JsspVariant, file_prefix: &str, algo_title: &str) {
    use benchmark_common::print_mode_summary;
    use crate::plots::{plot_convergence_jssp, plot_stagnation};

    let data = la21();

    let runs_n = paper_runs(DEFAULT_RUNS);
    let max_gen = paper_max_generations(DEFAULT_MAX_GEN);
    let stag = paper_stagnation_limit(DEFAULT_STAG);

    let modes = benchmark_common::modes_for_run();
    println!(
        "\n=== {} — LA21 JSSP ({} LIMIT mode(s)) ===",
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
            let (gr, best, gen_opt) = run_single(variant, mode, &data, &mut rng);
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
            "Hu et al. (2023) LA21 JSSP",
        );

        let conv_name = format!("{}_{}_convergence.png", file_prefix, mode.slug());
        let stag_name = format!("{}_{}_stagnation.png", file_prefix, mode.slug());
        plot_convergence_jssp(
            &runs,
            &conv_name,
            &format!("{} — {} — Convergence", algo_title, mode.title()),
            OPTIMAL,
        );
        plot_stagnation(
            &runs,
            &stag_name,
            &format!("{} — {} — Stagnation", algo_title, mode.title()),
        );
    }
}
