use plotters::prelude::*;
use rand::seq::SliceRandom;
use rand::Rng;

const NUM_JOBS: usize = 15;
const NUM_MACHINES: usize = 10;
const NUM_OPS: usize = NUM_JOBS * NUM_MACHINES;
const POPULATION_SIZE: usize = 100;
const CROSSOVER_RATE: f64 = 0.75;
const MUTATION_RATE: f64 = 0.15;
const MUTATION_REPS: usize = 4;
const NEIGHBORHOOD_PCT: f64 = 0.10;
const MAX_GENERATIONS: usize = 100_000;
const TOURNAMENT_SIZE: usize = 2;
const STAGNATION_LIMIT: usize = 10_000;
const RUNS: usize = 20;
const OPTIMAL: f64 = 1046.0;
const OPTIMAL_EPS: f64 = 0.5;

use benchmark_common::jssp_la21::{self, La21Data};

type JobData = La21Data;

fn makespan(chromosome: &[u8], data: &JobData) -> u32 {
    jssp_la21::makespan(chromosome, data)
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

#[derive(Clone)]
struct Individual {
    chromosome: Vec<u8>,
    fitness: u32,
}

fn tournament_select<'a>(pop: &'a [Individual], rng: &mut impl Rng) -> &'a Individual {
    let mut best = rng.gen_range(0..pop.len());
    for _ in 1..TOURNAMENT_SIZE {
        let idx = rng.gen_range(0..pop.len());
        if pop[idx].fitness < pop[best].fitness {
            best = idx;
        }
    }
    &pop[best]
}

fn pox_fill_child(
    donor_positions: &[u8],
    filler: &[u8],
    in_set1: &impl Fn(u8) -> bool,
    keep_in_set: bool,
) -> Vec<u8> {
    let mut child = vec![255u8; NUM_OPS];
    for (i, &g) in donor_positions.iter().enumerate() {
        if in_set1(g) == keep_in_set {
            child[i] = g;
        }
    }
    let mut idx = 0;
    for &g in filler {
        if in_set1(g) != keep_in_set {
            while idx < NUM_OPS && child[idx] != 255 {
                idx += 1;
            }
            if idx < NUM_OPS {
                child[idx] = g;
            }
        }
    }
    child
}

fn pox_crossover(p1: &Individual, p2: &Individual, rng: &mut impl Rng) -> (Individual, Individual) {
    let n1 = rng.gen_range(1..NUM_JOBS);
    let mut jobs: Vec<usize> = (0..NUM_JOBS).collect();
    jobs.shuffle(rng);
    let set1: Vec<usize> = jobs[..n1].to_vec();
    let in_set1 = |j: u8| set1.contains(&(j as usize));

    let c1 = pox_fill_child(&p1.chromosome, &p2.chromosome, &in_set1, true);
    let c2 = pox_fill_child(&p2.chromosome, &p1.chromosome, &in_set1, false);

    (
        Individual {
            chromosome: c1,
            fitness: 0,
        },
        Individual {
            chromosome: c2,
            fitness: 0,
        },
    )
}

fn neighborhood_mutation(ind: &mut Individual, data: &JobData, rng: &mut impl Rng) {
    if rng.gen::<f64>() >= MUTATION_RATE { return; }
    let window = ((NUM_OPS as f64) * NEIGHBORHOOD_PCT) as usize;
    let window = window.max(2);

    for _ in 0..MUTATION_REPS {
        let start = rng.gen_range(0..NUM_OPS.saturating_sub(window));
        let end = (start + window).min(NUM_OPS);
        let mut new_chrom = ind.chromosome.clone();
        new_chrom[start..end].shuffle(rng);
        let new_fit = makespan(&new_chrom, data);
        if new_fit < ind.fitness {
            ind.chromosome = new_chrom;
            ind.fitness = new_fit;
        }
    }
}

struct RunResult {
    fitness_history: Vec<f64>,
    stagnation_points: Vec<usize>,
    best: u32,
}

fn run_once(data: &JobData, max_gen: usize, stag_limit: usize, rng: &mut impl Rng) -> RunResult {
    let mut pop: Vec<Individual> = (0..POPULATION_SIZE)
        .map(|_| {
            let c = random_chromosome(rng);
            let f = makespan(&c, data);
            Individual { chromosome: c, fitness: f }
        })
        .collect();
    pop.sort_by_key(|i| i.fitness);

    let mut best_ever = pop[0].fitness;
    let mut best_chrom = pop[0].clone();
    let mut fitness_history = vec![best_ever as f64];
    let mut stagnation_points = Vec::new();
    let mut stagnation = 0usize;

    for gen in 1..=max_gen {
        let mut new_pop: Vec<Individual> = Vec::with_capacity(POPULATION_SIZE);

        while new_pop.len() < POPULATION_SIZE {
            let p1 = tournament_select(&pop, rng);
            let p2 = tournament_select(&pop, rng);

            if rng.gen::<f64>() < CROSSOVER_RATE {
                let (mut c1, mut c2) = pox_crossover(p1, p2, rng);
                c1.fitness = makespan(&c1.chromosome, data);
                c2.fitness = makespan(&c2.chromosome, data);
                neighborhood_mutation(&mut c1, data, rng);
                neighborhood_mutation(&mut c2, data, rng);
                new_pop.push(c1);
                if new_pop.len() < POPULATION_SIZE { new_pop.push(c2); }
            } else {
                let mut c = p1.clone();
                neighborhood_mutation(&mut c, data, rng);
                new_pop.push(c);
            }
        }


        new_pop.sort_by_key(|i| i.fitness);
        if new_pop[0].fitness > best_chrom.fitness {
            new_pop[POPULATION_SIZE - 1] = best_chrom.clone();
            new_pop.sort_by_key(|i| i.fitness);
        }
        new_pop.truncate(POPULATION_SIZE);
        pop = new_pop;

        if pop[0].fitness < best_ever {
            best_ever = pop[0].fitness;
            best_chrom = pop[0].clone();
            stagnation = 0;
        } else {
            stagnation += 1;
            if stagnation == 1 { stagnation_points.push(gen); }
        }
        fitness_history.push(best_ever as f64);

        if stagnation >= stag_limit {
            break;
        }

        if gen % 5000 == 0 {
            println!("    Gen {:6} | Best: {}", gen, best_ever);
        }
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
        OPTIMAL,
        "Makespan",
        benchmark_common::plots::y_span::JSSP,
    );
}

fn plot_stagnation(results: &[RunResult], filename: &str, title: &str) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();
    root.titled(title, ("monospace", 24).into_font()).ok();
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

    println!("\n=== Simple Classical GA for JSSP (Paper Params, No Triadic) ===");
    println!("Paper: Hu et al. (2023) | Instance: LA21 (15x10) | Optimal: 1046");
    println!("Pop:100 | POX:75% | NbrMut:15%(x4) | Tournament(2) | Runs:{}", runs_n);
    println!("================================================================\n");

    let data = jssp_la21::la21_data();
    let mut all: Vec<RunResult> = Vec::new();
    let mut bests: Vec<u32> = Vec::new();

    let mut gens_to_opt: Vec<Option<usize>> = Vec::new();
    let mut gens_executed: Vec<usize> = Vec::new();

    for run in 0..runs_n {
        let mut rng = rand::thread_rng();
        let r = run_once(&data, max_gen, stag, &mut rng);
        let gen_opt = benchmark_common::scan_gen_to_optimal(&r.fitness_history, OPTIMAL, OPTIMAL_EPS);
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
    println!("SIMPLE CLASSICAL GA (NO TRIADIC) JSSP — {} Runs", runs_n);
    println!("================================================================");
    println!("Optimal:    {}", OPTIMAL as u32);
    println!("Best:       {}", min);
    println!("Worst:      {}", max);
    println!("Mean:       {:.2}", mean);
    println!("Std Dev:    {:.2}", std_dev);
    println!("Paper IGA:  best=1046, avg=1046");
    println!("================================================================\n");

    benchmark_common::print_convergence_speed_summary(
        OPTIMAL,
        OPTIMAL_EPS,
        &gens_to_opt,
        &gens_executed,
        max_gen,
        "Hu et al. (2023) LA21 JSSP",
    );

    plot_convergence(&all, "simple_classical_jssp_paper_convergence.png",
        "Simple Classical GA JSSP — LA21 Convergence");
    plot_stagnation(&all, "simple_classical_jssp_paper_stagnation.png",
        "Simple Classical GA JSSP — LA21 Stagnation");
}
