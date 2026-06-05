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

#[derive(Clone)]
struct Cluster {
    center: Individual,
    members: Vec<Individual>,
}

fn hamming_distance(a: &[usize], b: &[usize]) -> usize {
    a.iter().zip(b.iter()).map(|(x, y)| if x != y { 1 } else { 0 }).sum()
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

fn uniform_random<'a>(cluster: &'a Cluster) -> &'a Individual {
    let mut rng = thread_rng();
    &cluster.members[rng.gen_range(0..cluster.members.len())]
}

fn cluster_population(population: &[Individual], radius: usize) -> Vec<Cluster> {
    let mut remaining = population.to_vec();
    remaining.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
    let mut clusters = Vec::new();
    while !remaining.is_empty() {

        let center = remaining.remove(0);
        let mut members = vec![center.clone()];
        let mut idxs = Vec::new();
        for (i, cand) in remaining.iter().enumerate() {
            if hamming_distance(&center.tour, &cand.tour) <= radius {
                members.push(cand.clone());
                idxs.push(i);
            }
        }
        for &i in idxs.iter().rev() {
            remaining.remove(i);
        }
        clusters.push(Cluster { center, members });
    }
    clusters
}

fn intra_cluster_evolution(
    cluster: &Cluster,
    cities: &[City],
    crossover_rate: f64,
    mutation_rate: f64,
) -> (Vec<Individual>, Individual) {
    let size = cluster.members.len();
    if size == 0 {
        return (vec![], cluster.center.clone());
    }
    let mut rng = thread_rng();
    let mut offspring = Vec::with_capacity(size);
    for _ in 0..size {
        let p1 = uniform_random(cluster);
        if rng.gen_bool(crossover_rate) {
            let p2 = uniform_random(cluster);
            let mut child = ox_crossover(p1, p2);
            swap_mutation(&mut child, mutation_rate);
            evaluate(&mut child, cities);
            offspring.push(child);
        } else {
            let mut copy = p1.clone();
            swap_mutation(&mut copy, mutation_rate);
            evaluate(&mut copy, cities);
            offspring.push(copy);
        }
    }
    let mut combined = offspring;
    combined.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
    let next = combined.into_iter().take(size).collect::<Vec<_>>();
    let champion = next[0].clone();
    (next, champion)
}

fn inter_cluster_evolution(
    champions: &[Individual],
    cities: &[City],
    crossover_rate: f64,
    mutation_rate: f64,
) -> Vec<Individual> {
    let n = champions.len();
    if n == 0 {
        return vec![];
    }
    let mut rng = thread_rng();
    let mut children = Vec::with_capacity(n);
    for _ in 0..n {
        if rng.gen_bool(crossover_rate) {
            let a = rng.gen_range(0..n);
            let b = rng.gen_range(0..n);
            let mut child = ox_crossover(&champions[a], &champions[b]);
            swap_mutation(&mut child, mutation_rate);
            evaluate(&mut child, cities);
            children.push(child);
        } else {
            let a = rng.gen_range(0..n);
            let mut copy = champions[a].clone();
            swap_mutation(&mut copy, mutation_rate);
            evaluate(&mut copy, cities);
            children.push(copy);
        }
    }
    let mut combined = champions.to_vec();
    combined.extend(children);
    combined.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
    combined.truncate(n);
    combined
}

fn add_random_immigrants(population: &mut Vec<Individual>, cities: &[City], count: usize) {
    let n = cities.len();
    let base: Vec<usize> = (0..n).collect();
    let mut rng = thread_rng();
    for _ in 0..count {
        let mut tour = base.clone();
        tour.shuffle(&mut rng);
        let mut ind = Individual { tour, distance: 0.0 };
        evaluate(&mut ind, cities);
        population.push(ind);
    }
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


    let mut max_generations = 50usize;
    let mut pop_size = 50usize;
    {
        let args: Vec<String> = env::args().collect();
        let mut i = 1;
        while i + 1 < args.len() {
            match args[i].as_str() {
                "--gens" => {
                    if let Ok(v) = args[i + 1].parse::<usize>() {
                        max_generations = v;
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

    let mut population = init_population(pop_size, n, &cities);
    let mut best = population.iter().min_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap()).unwrap().clone();


    let mut cluster_radius: usize = 3;
    let crossover_rate = 0.7;
    let mut mutation_rate = 0.20;
    let elitism = 2;

    let mut convergence = Vec::with_capacity(max_generations);
    let mut stagnation_trace = Vec::with_capacity(max_generations);
    let mut stagnation_count: usize = 0;
    let mut last_best = best.distance;

    for gen in 0..max_generations {

        if gen < 30 {
            let progress = gen as f64 / 30.0;
            mutation_rate = 0.20 * (0.02 / 0.20_f64).powf(progress);
        } else {
            mutation_rate = 0.02;
        }


        population.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
        let elites: Vec<Individual> = population.iter().take(elitism).cloned().collect();
        let mut clusters = cluster_population(&population, cluster_radius);


        let mut new_population = Vec::with_capacity(population.len());
        let mut champions = Vec::new();
        for cl in clusters.iter() {
            let (next_members, champ) = intra_cluster_evolution(cl, &cities, crossover_rate, mutation_rate);
            new_population.extend(next_members);
            champions.push(champ);
        }


        let evolved_champions = inter_cluster_evolution(&champions, &cities, crossover_rate, mutation_rate);
        new_population.extend(evolved_champions);


        new_population.extend(elites);
        add_random_immigrants(&mut new_population, &cities, 2);


        new_population.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());
        new_population.truncate(population.len());
        population = new_population;


        if population[0].distance + 1e-9 < best.distance {
            best = population[0].clone();
        }
        if (best.distance - last_best).abs() < 1e-9 {
            stagnation_count += 1;
        } else {
            stagnation_count = 0;
            last_best = best.distance;
        }


        let num_clusters = clusters.len();
        if num_clusters < 2 {
            cluster_radius = cluster_radius.saturating_sub(1).max(1);
        } else if num_clusters > 6 {
            cluster_radius = (cluster_radius + 1).min(n);
        }

        if gen % 10 == 0 {
            println!("Gen {gen:4}: best = {:.2}, clusters = {}", best.distance, num_clusters);
        }
        convergence.push(best.distance);
        stagnation_trace.push(stagnation_count);
    }

    plot_convergence(
        &convergence,
        "peirce_simple_tsp_convergence.png",
        "Peircean GA (Simple) TSP - Convergence",
        Some(3323.0),
    )?;
    plot_stagnation(&stagnation_trace, "peirce_simple_tsp_stagnation.png", "Peircean GA (Simple) TSP - Stagnation")?;

    println!("Best distance found: {:.5}", best.distance);
    println!("Convergence plot: peirce_simple_tsp_convergence.png");
    println!("Stagnation plot: peirce_simple_tsp_stagnation.png");
    Ok(())
}
