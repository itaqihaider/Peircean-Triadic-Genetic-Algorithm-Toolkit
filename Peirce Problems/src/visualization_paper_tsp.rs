use benchmark_common::plots::{plot_convergence_dual, y_span};
use plotters::prelude::*;

pub struct RunResult {
    pub fitness_history: Vec<f32>,
    pub stagnation_points: Vec<usize>,
}

pub fn plot_convergence(results: &[RunResult], filename: &str, title: &str, optimal: Option<f32>) {
    let opt = optimal.unwrap_or(3323.0) as f64;
    let histories: Vec<Vec<f64>> = results
        .iter()
        .map(|r| r.fitness_history.iter().map(|&v| v as f64).collect())
        .collect();
    plot_convergence_dual(&histories, filename, title, opt, "Tour Distance", y_span::TSP);
}

pub fn plot_stagnation_analysis(results: &[RunResult], filename: &str, title: &str) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let title_font = ("monospace", 28).into_font();
    root.titled(title, title_font).ok();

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
    let max_run = results.len();

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .x_label_area_size(80)
        .y_label_area_size(100)
        .build_cartesian_2d(0usize..max_gen, 0usize..max_run)
        .unwrap();

    let axis_font = ("monospace", 16).into_font();
    chart
        .configure_mesh()
        .label_style(axis_font)
        .x_desc("Generation")
        .y_desc("Run")
        .draw()
        .ok();

    chart
        .draw_series(data.iter().map(|(g, r)| Circle::new((*g, *r), 5, RED.filled())))
        .unwrap();

    root.present().unwrap();
    println!("Saved stagnation analysis: {}", filename);
}
