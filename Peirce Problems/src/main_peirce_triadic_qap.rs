use peirce_tsp::limit_postprocess;
use peirce_tsp::peirce_triadic_qap::PeirceTriadicQAP;
use peirce_tsp::qap_problem::QAPProblem;
use peirce_tsp::visualization_qap;
use rand::rngs::StdRng;
use rand::SeedableRng;
use triadic_rust::data_types::triadic_type::Ttypes;

const RUNS: usize = 20;
const RNG_PEIRCE_QAP: u64 = 0x505F5141505F4153u64;

fn main() {
    let optimal = QAPProblem::nug5().optimal_cost;
    println!(
        "\n🚀 Peirce Triadic GA for QAP (5×5, optimum {:.0})",
        optimal
    );
    println!("═══════════════════════════════════════════════════════════");
    println!(
        "Peirce = clustering + cross-pool evolution on top of the same QAP encoding.\n\
         Compare `peirce_triadic_qap_convergence.png` with classical-tsp’s for the same runs count.\n"
    );

    let mut all_results = Vec::new();

    for run in 0..RUNS {
        println!("Run {}/{}", run + 1, RUNS);

        let mut rng = StdRng::seed_from_u64(
            RNG_PEIRCE_QAP
                .wrapping_mul(1_000_003)
                .wrapping_add(run as u64),
        );

        let problem = QAPProblem::nug5();
        let mut ga = PeirceTriadicQAP::new(problem);

        ga.initialize(&mut rng);

        while !ga.has_converged() {
            ga.evolve(&mut rng);

            if ga.generation % 100 == 0 {
                let best_fitness = ga
                    .best_ever
                    .as_ref()
                    .map(|b| b.fitness.get_value())
                    .unwrap_or(f32::INFINITY);
                let (t, l, f) = (
                    ga.true_pool.individuals.len(),
                    ga.limit_pool.individuals.len(),
                    ga.false_pool.individuals.len(),
                );
                let clusters = ga.true_pool.clusters.len()
                    + ga.limit_pool.clusters.len()
                    + ga.false_pool.clusters.len();
                println!(
                    "Gen {:4} | Best QAP cost: {:.1} | TRUE: {:3} | LIMIT: {:3} | FALSE: {:3} | Clusters: {} | Stagnation: {}",
                    ga.generation,
                    best_fitness,
                    t,
                    l,
                    f,
                    clusters,
                    ga.stagnation_count
                );
            }
        }

        let best_fitness = ga
            .best_ever
            .as_ref()
            .map(|b| b.fitness.get_value())
            .unwrap_or(f32::INFINITY);
        println!(
            "Run {} Complete: Best QAP cost = {:.1}, Generations = {}",
            run + 1,
            best_fitness,
            ga.generation
        );

        all_results.push(ga);
    }

    let total_limit: usize = all_results
        .iter()
        .map(|ga| ga.limit_pool.individuals.len())
        .sum();
    if let Some(last) = all_results.last_mut() {
        limit_postprocess::maybe_run_qap_limit_menu(last, total_limit);
    }

    println!("\n📊 Generating graphs...");
    let conv_title = format!(
        "Peirce triadic — 5×5 QAP (best cost / gen, opt {:.0})",
        optimal
    );
    let stag_title = format!("Peirce triadic — stagnation (5×5 QAP, opt {:.0})", optimal);
    visualization_qap::plot_convergence(
        &all_results,
        "peirce_qap_convergence.png",
        &conv_title,
        Some(optimal),
    );
    visualization_qap::plot_stagnation_analysis(
        &all_results,
        "peirce_triadic_qap_stagnation.png",
        &stag_title,
    );

    let best_values: Vec<f32> = all_results
        .iter()
        .map(|r| {
            r.best_ever
                .as_ref()
                .map(|b| b.fitness.get_value())
                .unwrap_or(f32::INFINITY)
        })
        .collect();

    let mean_best = best_values.iter().sum::<f32>() / best_values.len().max(1) as f32;
    let min_best = best_values.iter().cloned().fold(f32::INFINITY, f32::min);
    let max_best = best_values.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

    println!("\n═══════════════════════════════════════════════════════════");
    println!(
        "FINAL RESULTS ({} Runs) — known optimum QAP cost: {:.0}",
        RUNS, optimal
    );
    println!("═══════════════════════════════════════════════════════════");
    println!("Best Value:  {:.1}", min_best);
    println!("Worst Value: {:.1}", max_best);
    println!("Mean Value:  {:.1}", mean_best);
    println!("═══════════════════════════════════════════════════════════\n");
}
