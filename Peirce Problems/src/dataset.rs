use crate::tsp_problem::{City, TSPProblem, DistanceMetric};


pub fn burma14_problem() -> (TSPProblem, f32) {
    let coords: Vec<(f32, f32)> = vec![
        (16.47, 96.10),
        (16.47, 94.44),
        (20.09, 94.55),
        (22.39, 93.37),
        (25.23, 97.24),
        (22.00, 96.05),
        (20.47, 97.02),
        (17.20, 96.29),
        (16.30, 97.38),
        (14.05, 98.12),
        (16.53, 97.38),
        (21.52, 95.59),
        (19.41, 97.13),
        (20.09, 92.55),
    ];
    let cities: Vec<City> = coords
        .into_iter()
        .enumerate()
        .map(|(i, (x, y))| City::new(x, y, i))
        .collect();
    let problem = TSPProblem::new_predefined_with_metric(cities, DistanceMetric::Geo);
    let optimal = 3323.0_f32;
    (problem, optimal)
}
