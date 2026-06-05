use benchmark_common::plots::{plot_convergence_dual, y_span};

pub struct GraphRun {
    pub fitness_history: Vec<f64>,
    pub stagnation_points: Vec<usize>,
}

pub fn plot_convergence(
    results: &[GraphRun],
    filename: &str,
    title: &str,
    optimal: f64,
    y_label: &str,
    min_y_span: f64,
) {
    let histories: Vec<Vec<f64>> = results
        .iter()
        .map(|r| r.fitness_history.clone())
        .collect();
    plot_convergence_dual(&histories, filename, title, optimal, y_label, min_y_span);
}

pub fn plot_convergence_jssp(results: &[GraphRun], filename: &str, title: &str, optimal: f64) {
    plot_convergence(results, filename, title, optimal, "Makespan", y_span::JSSP);
}

pub fn plot_convergence_qap(results: &[GraphRun], filename: &str, title: &str, optimal: f64) {
    plot_convergence(results, filename, title, optimal, "Cost", y_span::QAP);
}

use plotters::prelude::*;

pub fn plot_stagnation(results: &[GraphRun], filename: &str, title: &str) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();
    root.titled(title, ("monospace", 20).into_font()).ok();
    let mut data: Vec<(usize, usize)> = Vec::new();
    for (run, r) in results.iter().enumerate() {
        for &g in &r.stagnation_points {
            data.push((g, run));
        }
    }
    if data.is_empty() {
        println!("No stagnation points for {}", filename);
        return;
    }
    let max_gen = data.iter().map(|(g, _)| *g).max().unwrap_or(1);
    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .x_label_area_size(80)
        .y_label_area_size(100)
        .build_cartesian_2d(0usize..max_gen.max(1), 0usize..results.len().max(1))
        .unwrap();
    chart
        .configure_mesh()
        .label_style(("monospace", 14).into_font())
        .x_desc("Generation")
        .y_desc("Run")
        .draw()
        .ok();
    chart
        .draw_series(
            data.iter()
                .map(|(g, r)| Circle::new((*g, *r), 4, RED.filled())),
        )
        .unwrap();
    root.present().unwrap();
    println!("Saved: {}", filename);
}
