use benchmark_common::{
    merge_best, paper_runs, pick_promoted_indices, print_mode_summary, print_paper_config,
    LimitRunMode,
};
use rand::thread_rng;
use rand::Rng;

use crate::classical_triadic_tsp::{ClassicalTriadicTSP, PoolCategory, TSPIndividual};
use crate::dataset::burma14_problem;
use crate::visualization;

const DEFAULT_RUNS: usize = 30;
const OPTIMAL: f32 = 3323.0;
const OPTIMAL_EPS: f64 = 15.0;

fn promote_limit(
    limit: &[TSPIndividual],
    mode: LimitRunMode,
    problem: &crate::tsp_problem::TSPProblem,
    rng: &mut impl Rng,
) -> Vec<TSPIndividual> {
    use triadic_rust::data_types::triadic::Triadic;
    use triadic_rust::t_enum::Degree;

    match mode {
        LimitRunMode::Baseline | LimitRunMode::AllFalse => Vec::new(),
        LimitRunMode::AllTrue => limit
            .iter()
            .map(|ind| {
                let mut p = ind.clone();
                for d in p.route_degrees.iter_mut() {
                    *d = Triadic::new(Degree::T);
                }
                p.category = PoolCategory::True;
                p.evaluate_fitness(problem);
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
                        for d in p.route_degrees.iter_mut() {
                            *d = Triadic::new(Degree::T);
                        }
                        p.category = PoolCategory::True;
                        p.evaluate_fitness(problem);
                        Some(p)
                    } else {
                        None
                    }
                })
                .collect()
        }
    }
}

fn run_single(mode: LimitRunMode, rng: &mut impl Rng) -> (ClassicalTriadicTSP, f32, Option<usize>) {
    let (problem, _) = burma14_problem();
    let mut ga = ClassicalTriadicTSP::new(problem.clone());
    ga.initialize(rng);

    while !ga.has_converged() {
        ga.evolve(rng);
    }

    let (phase1_best, limit_snapshot) = ga.phase1_snapshot();

    let final_best = if mode == LimitRunMode::Baseline {
        phase1_best
    } else if mode.runs_phase2() {
        let promoted = promote_limit(&limit_snapshot, mode, &problem, rng);
        let phase2_best = ga.run_phase2_promoted(promoted, rng);
        merge_best(phase1_best as f64, Some(phase2_best as f64)) as f32
    } else {
        phase1_best
    };

    let history_f64: Vec<f64> = ga
        .fitness_history
        .iter()
        .map(|&v| v as f64)
        .collect();
    let gen_to_opt = benchmark_common::scan_gen_to_optimal(
        &history_f64,
        OPTIMAL as f64,
        OPTIMAL_EPS,
    );

    (ga, final_best, gen_to_opt)
}

pub fn run_all_modes(file_prefix: &str, algo_title: &str) {
    let runs_n = paper_runs(DEFAULT_RUNS);
    print_paper_config(runs_n, benchmark_common::paper_max_generations(5000), 0);

    let modes = benchmark_common::modes_for_run();
    println!(
        "\n=== {} — burma14 TSP ({} LIMIT mode(s)) ===",
        algo_title,
        modes.len()
    );
    println!("Runs: {} | Optimal: {:.0}\n", runs_n, OPTIMAL);
    benchmark_common::print_modes_banner(&modes);

    let max_gen = benchmark_common::paper_max_generations(5000);

    for mode in modes {
        let mut all_results: Vec<ClassicalTriadicTSP> = Vec::new();
        let mut bests: Vec<f64> = Vec::new();
        let mut gens_to_opt: Vec<Option<usize>> = Vec::new();
        let mut gens_executed: Vec<usize> = Vec::new();

        for run in 0..runs_n {
            let mut rng = thread_rng();
            let (gr, best, gen_opt) = run_single(mode, &mut rng);
            let hist_f64: Vec<f64> = gr.fitness_history.iter().map(|&v| v as f64).collect();
            let gens_run = benchmark_common::generations_executed(&hist_f64);
            let gen_str = gen_opt
                .map(|g| g.to_string())
                .unwrap_or_else(|| "—".to_string());
            println!(
                "  [{}] Run {:2}/{} | Best: {:.2} | Gen@ε-opt: {} | Gens run: {}",
                mode.slug(),
                run + 1,
                runs_n,
                best,
                gen_str,
                gens_run
            );
            all_results.push(gr);
            bests.push(best as f64);
            gens_to_opt.push(gen_opt);
            gens_executed.push(gens_run);
        }

        print_mode_summary(mode, OPTIMAL as f64, &bests);
        benchmark_common::print_convergence_speed_summary(
            OPTIMAL as f64,
            OPTIMAL_EPS,
            &gens_to_opt,
            &gens_executed,
            max_gen,
            "Ehtasham-ul-Haq et al. (2019) burma14 TSP",
        );

        let conv = format!("{}_{}_convergence.png", file_prefix, mode.slug());
        let stag = format!("{}_{}_stagnation.png", file_prefix, mode.slug());
        visualization::plot_convergence(&all_results, &conv, Some(OPTIMAL));
        visualization::plot_stagnation_analysis(&all_results, &stag);
    }
}
