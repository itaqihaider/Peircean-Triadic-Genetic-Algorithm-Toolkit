use peirce_tsp::dataset::burma14_problem;
use peirce_tsp::limit_postprocess;
use peirce_tsp::peirce_triadic_tsp::PeirceTriadicTSP;
use peirce_tsp::visualization;
use rand::thread_rng;
use triadic_rust::data_types::triadic_type::Ttypes;

const RUNS: usize = 1;

fn main() {
    println!("\n🚀 Peirce Triadic GA for Traveling Salesman Problem");
    println!("═══════════════════════════════════════════════════════════\n");

    let mut all_results = Vec::new();
    let (_, optimal_len) = burma14_problem();

    for run in 0..RUNS {
        println!("Run {}/{}", run + 1, RUNS);

        let mut rng = thread_rng();
        let (problem, _) = burma14_problem();
        let mut ga = PeirceTriadicTSP::new(problem);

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
                    "Gen {:4} | Best: {:.2} | TRUE: {:3} | LIMIT: {:3} | FALSE: {:3} | Clusters: {} | Stagnation: {}",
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
            "Run {} Complete: Best = {:.2}, Generations = {}",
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
        limit_postprocess::maybe_run_tsp_limit_menu(last, total_limit);
    }

    println!("\n📊 Generating graphs...");
    visualization::plot_convergence(&all_results, "peirce_triadic_tsp_convergence.png", Some(optimal_len));
    visualization::plot_stagnation_analysis(&all_results, "peirce_triadic_tsp_stagnation.png");

    let best_values: Vec<f32> = all_results
        .iter()
        .map(|r| {
            r.best_ever
                .as_ref()
                .map(|b| b.fitness.get_value())
                .unwrap_or(f32::INFINITY)
        })
        .collect();

    let mean_best = best_values.iter().sum::<f32>() / best_values.len() as f32;
    let min_best = best_values.iter().cloned().fold(f32::INFINITY, f32::min);
    let max_best = best_values.iter().cloned().fold(f32::NEG_INFINITY, f32::max);

    println!("\n═══════════════════════════════════════════════════════════");
    println!("FINAL RESULTS ({} Runs)", RUNS);
    println!("═══════════════════════════════════════════════════════════");
    println!("Best Value:  {:.2}", min_best);
    println!("Worst Value: {:.2}", max_best);
    println!("Mean Value:  {:.2}", mean_best);
    println!("═══════════════════════════════════════════════════════════\n");
}
