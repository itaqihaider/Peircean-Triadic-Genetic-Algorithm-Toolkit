use benchmark_common::plots::{plot_convergence_dual, y_span};
use plotters::prelude::*;
use crate::classical_triadic_tsp::ClassicalTriadicTSP;


pub fn plot_convergence(results: &[ClassicalTriadicTSP], filename: &str, optimal: Option<f32>) {
    let opt = optimal.unwrap_or(3323.0) as f64;
    let histories: Vec<Vec<f64>> = results
        .iter()
        .map(|r| r.fitness_history.iter().map(|&v| v as f64).collect())
        .collect();
    plot_convergence_dual(
        &histories,
        filename,
        "Convergence Curve - burma14 (GEO)",
        opt,
        "Tour Distance",
        y_span::TSP,
    );
}


pub fn plot_stagnation_analysis(results: &[ClassicalTriadicTSP], filename: &str) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let title_font = ("monospace", 30).into_font();
    root.titled("Stagnation Points - burma14 (GEO)", title_font).ok();

    let mut stagnation_data: Vec<(usize, usize)> = Vec::new();
    for (run_idx, result) in results.iter().enumerate() {
        for &stagnation_gen in &result.stagnation_points {
            stagnation_data.push((stagnation_gen, run_idx));
        }
    }

    if stagnation_data.is_empty() {
        println!("⚠️  No stagnation points found for visualization");
        return;
    }

    let max_gen = stagnation_data.iter().map(|(g, _)| *g).max().unwrap_or(1000);
    let max_run = results.len();

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .x_label_area_size(80)
        .y_label_area_size(100)
        .build_cartesian_2d(0usize..max_gen.max(1), 0usize..max_run.max(1))
        .unwrap();

    let axis_font = ("monospace", 16).into_font();
    chart
        .configure_mesh()
        .x_label_formatter(&|x| format!("{}", x))
        .y_label_formatter(&|y| format!("{}", y))
        .label_style(axis_font)
        .x_desc("Generation")
        .y_desc("Run Number")
        .draw()
        .ok();

    chart
        .draw_series(stagnation_data.iter().map(|(gen, run)| {
            Circle::new((*gen, *run), 5, RED.filled())
        }))
        .unwrap();

    root.present().unwrap();
    println!("✅ Saved stagnation analysis: {}", filename);
}
