use plotters::prelude::*;


pub fn zoom_y_range(min_v: f64, max_v: f64, min_span: f64) -> (f64, f64) {
    let mut lo = min_v;
    let mut hi = max_v;
    if !lo.is_finite() {
        lo = hi;
    }
    if !hi.is_finite() {
        hi = lo;
    }
    if !lo.is_finite() && !hi.is_finite() {
        return (0.0, 1.0);
    }
    let data_span = (hi - lo).max(1e-9);
    let span = data_span.max(min_span);
    let center = (lo + hi) / 2.0;
    let half = span / 2.0 * 1.08;
    (center - half, center + half)
}

fn collect_bounds(histories: &[Vec<f64>]) -> (f64, f64, f64) {
    let max_gen = histories
        .iter()
        .map(|h| h.len())
        .max()
        .unwrap_or(2)
        .saturating_sub(1) as f64;
    let min_fit = histories
        .iter()
        .flat_map(|h| h.iter())
        .cloned()
        .fold(f64::INFINITY, f64::min);
    let max_fit = histories
        .iter()
        .flat_map(|h| h.iter())
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);
    (max_gen, min_fit, max_fit)
}


pub fn plot_convergence_dual(
    histories: &[Vec<f64>],
    filename: &str,
    title: &str,
    optimal: f64,
    fitness_y_label: &str,
    min_y_span: f64,
) {
    if histories.is_empty() {
        println!("No histories to plot for {}", filename);
        return;
    }

    let (max_gen, min_fit, max_fit) = collect_bounds(histories);
    let max_gen = max_gen.max(1.0);
    let (y_lo, y_hi) = zoom_y_range(min_fit, max_fit, min_y_span);

    let gap_max = histories
        .iter()
        .flat_map(|h| h.iter().map(|&v| (v - optimal).max(0.0)))
        .fold(0.0f64, f64::max);
    let gap_hi = (gap_max * 1.15).max(min_y_span * 0.02).max(1.0);

    let root = BitMapBackend::new(filename, (1200, 1000)).into_drawing_area();
    root.fill(&WHITE).unwrap();
    let full_title = format!(
        "{}\n(top: excess over optimal | bottom: zoomed {})",
        title, fitness_y_label
    );
    root.titled(&full_title, ("monospace", 18).into_font())
        .ok();

    let areas = root.split_evenly((2, 1));


    let mut gap_chart = ChartBuilder::on(&areas[0])
        .margin(15)
        .x_label_area_size(50)
        .y_label_area_size(70)
        .build_cartesian_2d(0f64..max_gen, 0f64..gap_hi)
        .unwrap();
    gap_chart
        .configure_mesh()
        .label_style(("monospace", 12).into_font())
        .x_desc("Generation")
        .y_desc("Excess over optimal")
        .draw()
        .ok();
    gap_chart
        .draw_series(std::iter::once(PathElement::new(
            vec![(0.0, 0.0), (max_gen, 0.0)],
            RED.mix(0.7).stroke_width(2),
        )))
        .unwrap();
    for (idx, h) in histories.iter().enumerate() {
        if h.is_empty() {
            continue;
        }
        let data: Vec<(f64, f64)> = h
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, (v - optimal).max(0.0)))
            .collect();
        gap_chart
            .draw_series(LineSeries::new(
                data,
                Palette99::pick(idx % 99).stroke_width(2),
            ))
            .unwrap();
    }


    let mut fit_chart = ChartBuilder::on(&areas[1])
        .margin(15)
        .x_label_area_size(50)
        .y_label_area_size(70)
        .build_cartesian_2d(0f64..max_gen, y_lo..y_hi)
        .unwrap();
    fit_chart
        .configure_mesh()
        .label_style(("monospace", 12).into_font())
        .x_desc("Generation")
        .y_desc(fitness_y_label)
        .draw()
        .ok();
    fit_chart
        .draw_series(std::iter::once(PathElement::new(
            vec![(0.0, optimal), (max_gen, optimal)],
            RED.mix(0.7).stroke_width(2),
        )))
        .unwrap();
    for (idx, h) in histories.iter().enumerate() {
        if h.is_empty() {
            continue;
        }
        let data: Vec<(f64, f64)> = h
            .iter()
            .enumerate()
            .map(|(i, &v)| (i as f64, v))
            .collect();
        fit_chart
            .draw_series(LineSeries::new(
                data,
                Palette99::pick(idx % 99).stroke_width(2),
            ))
            .unwrap();
    }

    root.present().unwrap();
    println!("Saved: {}", filename);
}


pub mod y_span {
    pub const TSP: f64 = 40.0;
    pub const JSSP: f64 = 80.0;
    pub const QAP: f64 = 30.0;
}
