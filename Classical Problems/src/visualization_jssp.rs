use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

use crate::classical_triadic_jssp::ClassicalTriadicJSSP;

pub fn plot_convergence(results: &[ClassicalTriadicJSSP], filename: &str, optimal: Option<f32>) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let title_font = ("monospace", 30).into_font();
    root.titled("Convergence Curve - LA01 (OR-Library, Lawrence 1984)", title_font)
        .ok();

    let max_gen = results
        .iter()
        .map(|r| r.fitness_history.len())
        .max()
        .unwrap_or(1000)
        .min(10000) as f32;

    let max_fit = results
        .iter()
        .flat_map(|r| r.fitness_history.iter())
        .cloned()
        .fold(0.0f32, f32::max)
        .max(100.0);

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .x_label_area_size(80)
        .y_label_area_size(100)
        .build_cartesian_2d(0f32..max_gen, 0f32..max_fit * 1.1)
        .unwrap();

    let axis_font = ("monospace", 16).into_font();
    chart
        .configure_mesh()
        .x_label_formatter(&|x| format!("{:.0}", x))
        .y_label_formatter(&|y| format!("{:.0}", y))
        .label_style(axis_font)
        .x_desc("Generation")
        .y_desc("Best Fitness (Makespan)")
        .draw()
        .ok();

    if let Some(opt) = optimal {
        chart
            .draw_series(std::iter::once(PathElement::new(
                vec![(0f32, opt), (max_gen, opt)],
                RED.mix(0.6).stroke_width(2),
            )))
            .unwrap();
    }

    for (idx, result) in results.iter().enumerate() {
        if result.fitness_history.is_empty() {
            continue;
        }
        let series_len = result.fitness_history.len().min(10000);
        let data: Vec<(f32, f32)> = (0..series_len)
            .map(|i| (i as f32, result.fitness_history[i]))
            .collect();
        let color = Palette99::pick(idx % 99);
        chart
            .draw_series(LineSeries::new(data, color.stroke_width(1)))
            .unwrap();

        let last_idx = (series_len - 1) as f32;
        let best_val = result.fitness_history[series_len - 1];
        let label = format!("Best {:.0}", best_val);
        let text_style = TextStyle::from(("monospace", 14).into_font())
            .color(&BLACK)
            .pos(Pos::new(HPos::Right, VPos::Center));
        let x_pos = (last_idx - (max_gen * 0.02)).max(0.0);
        chart
            .draw_series(std::iter::once(Text::new(label, (x_pos, best_val), text_style)))
            .ok();
    }

    root.present().unwrap();
    println!("✅ Saved convergence graph: {}", filename);
}

pub fn plot_stagnation_analysis(results: &[ClassicalTriadicJSSP], filename: &str) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let title_font = ("monospace", 30).into_font();
    root.titled("Stagnation Points - LA01 (OR-Library)", title_font).ok();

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
        .draw_series(
            stagnation_data
                .iter()
                .map(|(gen, run)| Circle::new((*gen, *run), 5, RED.filled())),
        )
        .unwrap();

    root.present().unwrap();
    println!("✅ Saved stagnation analysis: {}", filename);
}
