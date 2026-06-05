use plotters::prelude::*;
use rand::{seq::SliceRandom, thread_rng, Rng};
use std::env;

#[derive(Clone, Copy, Debug)]
struct City {
    x: f64,
    y: f64,
}

fn burma14() -> Vec<City> {

    vec![
        City { x: 16.47, y: 96.10 },
        City { x: 16.47, y: 94.44 },
        City { x: 20.09, y: 92.54 },
        City { x: 22.39, y: 93.37 },
        City { x: 25.23, y: 97.24 },
        City { x: 22.00, y: 96.05 },
        City { x: 20.47, y: 97.02 },
        City { x: 17.20, y: 96.29 },
        City { x: 16.30, y: 97.38 },
        City { x: 14.05, y: 98.12 },
        City { x: 16.53, y: 97.38 },
        City { x: 21.52, y: 95.59 },
        City { x: 19.41, y: 97.13 },
        City { x: 20.09, y: 94.55 },
    ]
}

fn euclidean(a: City, b: City) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    (dx * dx + dy * dy).sqrt()
}

fn tour_length(tour: &[usize], cities: &[City]) -> f64 {
    let mut total = 0.0;
    for i in 0..tour.len() {
        let a = cities[tour[i]];
        let b = cities[tour[(i + 1) % tour.len()]];
        total += euclidean(a, b);
    }
    total
}

#[derive(Clone)]
struct Individual {
    tour: Vec<usize>,
    distance: f64,
}

fn evaluate(ind: &mut Individual, cities: &[City]) {
    ind.distance = tour_length(&ind.tour, cities);
}

fn init_population(pop_size: usize, n: usize, cities: &[City]) -> Vec<Individual> {
    let mut rng = thread_rng();
    let mut population = Vec::with_capacity(pop_size);
    let base: Vec<usize> = (0..n).collect();
    for _ in 0..pop_size {
        let mut tour = base.clone();
        tour.shuffle(&mut rng);
        let mut ind = Individual { tour, distance: 0.0 };
        evaluate(&mut ind, cities);
        population.push(ind);
    }
    population
}

fn tournament_selection<'a>(population: &'a [Individual], k: usize) -> &'a Individual {
    let mut rng = thread_rng();
    let mut best: Option<&Individual> = None;
    for _ in 0..k {
        let cand = &population[rng.gen_range(0..population.len())];
        if best.map_or(true, |b| cand.distance < b.distance) {
            best = Some(cand);
        }
    }
    best.unwrap()
}


fn ox_crossover(parent1: &Individual, parent2: &Individual) -> Individual {
    let n = parent1.tour.len();
    let mut rng = thread_rng();
    let mut c1 = rng.gen_range(0..n);
    let mut c2 = rng.gen_range(0..n);
    if c1 > c2 {
        std::mem::swap(&mut c1, &mut c2);
    }

    let mut child = vec![usize::MAX; n];

    for i in c1..=c2 {
        child[i] = parent1.tour[i];
    }

    let mut idx = (c2 + 1) % n;
    for &gene in &parent2.tour {
        if child.contains(&gene) {
            continue;
        }
        while child[idx] != usize::MAX {
            idx = (idx + 1) % n;
        }
        child[idx] = gene;
        idx = (idx + 1) % n;
    }
    Individual { tour: child, distance: 0.0 }
}

fn swap_mutation(ind: &mut Individual, rate: f64) {
    let mut rng = thread_rng();
    if rng.gen_bool(rate) {
        let n = ind.tour.len();
        let i = rng.gen_range(0..n);
        let mut j = rng.gen_range(0..n);
        if i == j {
            j = (j + 1) % n;
        }
        ind.tour.swap(i, j);
    }
}

fn evolve(
    population: &mut Vec<Individual>,
    cities: &[City],
    crossover_rate: f64,
    mutation_rate: f64,
    elitism: usize,
    tour_k: usize,
) {
    population.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
    let mut next = Vec::with_capacity(population.len());

    for i in 0..elitism.min(population.len()) {
        next.push(population[i].clone());
    }
    let mut rng = thread_rng();
    while next.len() < population.len() {
        let p1 = tournament_selection(population, tour_k);
        let p2 = tournament_selection(population, tour_k);
        let mut child = if rng.gen_bool(crossover_rate) {
            ox_crossover(p1, p2)
        } else {
            p1.clone()
        };
        swap_mutation(&mut child, mutation_rate);
        evaluate(&mut child, cities);
        next.push(child);
    }
    *population = next;
}

fn plot_convergence(data: &[f64], path: &str, title: &str, optimal: Option<f64>) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new(path, (1024, 768)).into_drawing_area();
    root.fill(&WHITE)?;
    let y_min = data.iter().cloned().fold(f64::INFINITY, f64::min);
    let y_max = data.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mut chart = ChartBuilder::on(&root)
        .caption(title, ("sans-serif", 30))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(0..(data.len().max(1)), y_min..y_max)?;
    chart.configure_mesh().draw()?;
    if let Some(opt) = optimal {
        chart.draw_series(LineSeries::new(
            (0..data.len().max(1)).map(|x| (x, opt)),
            &RED.mix(0.6),
        ))?;
    }
    chart.draw_series(LineSeries::new(
        (0..data.len()).map(|i| (i, data[i])),
        &BLUE,
    ))?
    .label("best distance")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &BLUE));

    if !data.is_empty() {
        let last_x = data.len() - 1;
        let best_val = data[last_x];
        chart.draw_series(std::iter::once(Text::new(
            format!("Best {:.0}", best_val),
            (last_x.saturating_sub((data.len() as f64 * 0.02) as usize), best_val),
            ("monospace", 16).into_font().color(&BLACK),
        )))?;
    }
    chart.configure_series_labels().border_style(&BLACK).draw()?;
    Ok(())
}

fn plot_stagnation(data: &[usize], path: &str, title: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = BitMapBackend::new(path, (1024, 768)).into_drawing_area();
    root.fill(&WHITE)?;
    let y_min = 0usize;
    let y_max = *data.iter().max().unwrap_or(&0);
    let mut chart = ChartBuilder::on(&root)
        .caption(title, ("sans-serif", 30))
        .margin(10)
        .x_label_area_size(40)
        .y_label_area_size(60)
        .build_cartesian_2d(0..(data.len().max(1)), y_min..y_max)?;
    chart.configure_mesh().draw()?;
    chart.draw_series(LineSeries::new(
        (0..data.len()).map(|i| (i, data[i])),
        &RED,
    ))?
    .label("stagnation count")
    .legend(|(x, y)| PathElement::new(vec![(x, y), (x + 20, y)], &RED));
    chart.configure_series_labels().border_style(&BLACK).draw()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cities = burma14();
    let n = cities.len();


    let mut pop_size = 50usize;
    let mut generations = 50usize;
    {
        let args: Vec<String> = env::args().collect();
        let mut i = 1;
        while i + 1 < args.len() {
            match args[i].as_str() {
                "--gens" => {
                    if let Ok(v) = args[i + 1].parse::<usize>() {
                        generations = v;
                    }
                    i += 2;
                }
                "--pop" => {
                    if let Ok(v) = args[i + 1].parse::<usize>() {
                        pop_size = v;
                    }
                    i += 2;
                }
                _ => { i += 1; }
            }
        }
    }

    let crossover_rate = 0.7;
    let mutation_rate = 0.02;
    let elitism = 2;
    let tour_k = 5;

    let mut population = init_population(pop_size, n, &cities);
    population.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
    let mut best = population[0].clone();

    let mut convergence = Vec::with_capacity(generations);
    let mut stagnation_trace = Vec::with_capacity(generations);
    let mut stagnation_count: usize = 0;
    let mut last_best = best.distance;

    for gen in 0..generations {
        evolve(&mut population, &cities, crossover_rate, mutation_rate, elitism, tour_k);
        population.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
        if population[0].distance + 1e-9 < best.distance {
            best = population[0].clone();
        }
        if (best.distance - last_best).abs() < 1e-9 {
            stagnation_count += 1;
        } else {
            stagnation_count = 0;
            last_best = best.distance;
        }
        if gen % 10 == 0 {
            println!("Gen {gen:4}: best = {:.2}", best.distance);
        }
        convergence.push(best.distance);
        stagnation_trace.push(stagnation_count);
    }

    plot_convergence(&convergence, "classical_simple_tsp_convergence.png", "Classical GA (Simple) TSP - Convergence", Some(3323.0))?;
    plot_stagnation(&stagnation_trace, "classical_simple_tsp_stagnation.png", "Classical GA (Simple) TSP - Stagnation")?;

    println!("Best distance found: {:.5}", best.distance);
    println!("Convergence plot: classical_simple_tsp_convergence.png");
    println!("Stagnation plot: classical_simple_tsp_stagnation.png");
    Ok(())
}
