use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

use crate::classical_triadic_qap::ClassicalTriadicQAP;


fn y_bounds_for_histories(results: &[ClassicalTriadicQAP], optimal: Option<f32>) -> (f32, f32) {
    let mut vmin = f32::INFINITY;
    let mut vmax = f32::NEG_INFINITY;
    for r in results {
        for &v in &r.fitness_history {
            if v.is_finite() {
                vmin = vmin.min(v);
                vmax = vmax.max(v);
            }
        }
    }
    if let Some(o) = optimal {
        if o.is_finite() {
            vmin = vmin.min(o);
            vmax = vmax.max(o);
        }
    }
    if !vmin.is_finite() || !vmax.is_finite() {
        return (0.0, 100.0);
    }
    if (vmax - vmin).abs() < 1e-3 {
        let c = vmin;
        return ((c - 8.0).max(0.0), c + 12.0);
    }
    let span = vmax - vmin;
    let pad_lo = span * 0.06;
    let pad_hi = span * 0.10;
    let ymin = (vmin - pad_lo).max(0.0);
    let ymax = vmax + pad_hi;
    (ymin, ymax)
}

pub fn plot_convergence(
    results: &[ClassicalTriadicQAP],
    filename: &str,
    chart_title: &str,
    optimal: Option<f32>,
) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let title_font = ("monospace", 28).into_font();
    root.titled(chart_title, title_font).ok();

    let max_gen = results
        .iter()
        .map(|r| r.fitness_history.len())
        .max()
        .unwrap_or(1)
        .max(2)
        .min(10000) as f32;

    let (y_min, y_max) = y_bounds_for_histories(results, optimal);

    let mut chart = ChartBuilder::on(&root)
        .margin(20)
        .x_label_area_size(80)
        .y_label_area_size(100)
        .build_cartesian_2d(0f32..max_gen, y_min..y_max)
        .unwrap();

    let axis_font = ("monospace", 16).into_font();
    chart
        .configure_mesh()
        .x_label_formatter(&|x| format!("{:.0}", x))
        .y_label_formatter(&|y| format!("{:.0}", y))
        .label_style(axis_font)
        .x_desc("Generation")
        .y_desc("Best Fitness (QAP cost)")
        .draw()
        .ok();

    if let Some(opt) = optimal {
        if opt.is_finite() {
            chart
                .draw_series(std::iter::once(PathElement::new(
                    vec![(0f32, opt), (max_gen, opt)],
                    RED.mix(0.6).stroke_width(2),
                )))
                .unwrap();
        }
    }

    for (idx, result) in results.iter().enumerate() {
        if result.fitness_history.is_empty() {
            continue;
        }
        let series_len = result.fitness_history.len().min(10000);
        let mut data: Vec<(f32, f32)> = Vec::with_capacity(series_len);
        for i in 0..series_len {
            let y = result.fitness_history[i];
            if y.is_finite() {
                data.push((i as f32, y));
            }
        }
        if data.is_empty() {
            continue;
        }

        let color = Palette99::pick(idx % 99);
        if data.len() == 1 {
            let p = data[0];
            chart
                .draw_series(std::iter::once(Circle::new((p.0, p.1), 4, color.filled())))
                .unwrap();
        } else {
            chart
                .draw_series(LineSeries::new(data.clone(), color.stroke_width(1)))
                .unwrap();
        }
    }


    let finals: Vec<f32> = results
        .iter()
        .filter_map(|r| r.fitness_history.iter().rev().find(|v| v.is_finite()).copied())
        .collect();
    if !finals.is_empty() {
        let span_y = (y_max - y_min).max(1e-4);
        let mn = finals.iter().cloned().fold(f32::INFINITY, f32::min);
        let mx = finals.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
        let label = if (mn - mx).abs() < 1e-2 {
            format!("Best ({} runs): {:.0}", finals.len(), mn)
        } else {
            format!("Best final {:.0}–{:.0} ({} runs)", mn, mx, finals.len())
        };
        let text_style = TextStyle::from(("monospace", 13).into_font())
            .color(&BLACK)
            .pos(Pos::new(HPos::Right, VPos::Bottom));
        let label_x = max_gen * 0.97;
        let label_y = y_min + span_y * 0.07;
        chart
            .draw_series(std::iter::once(Text::new(label, (label_x, label_y), text_style)))
            .ok();
    }

    root.present().unwrap();
    println!("✅ Saved convergence graph: {}", filename);
}

pub fn plot_stagnation_analysis(
    results: &[ClassicalTriadicQAP],
    filename: &str,
    chart_title: &str,
) {
    let root = BitMapBackend::new(filename, (1200, 800)).into_drawing_area();
    root.fill(&WHITE).unwrap();

    let title_font = ("monospace", 28).into_font();
    root.titled(chart_title, title_font).ok();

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
