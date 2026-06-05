use rand::Rng;
use rand::seq::SliceRandom;

const POPULATION_SIZE: usize = 200;
const CROSSOVER_RATE: f32 = 0.7;
const MUTATION_RATE: f32 = 0.02;
const NUM_CROSSOVER_POINTS: usize = 4;
const MAX_GENERATIONS: usize = 10_000;
const STOP_COUNT: usize = 500;
const TOURNAMENT_SIZE: usize = 5;

const DIMENSION: usize = 5;
const X_MIN: f32 = -10.0;
const X_MAX: f32 = 10.0;
const GLOBAL_MINIMUM: f32 = 0.0;

const BITS_PER_DIMENSION: usize = 32;
const CHROMOSOME_LENGTH: usize = DIMENSION * BITS_PER_DIMENSION;

const RUNS: usize = 30;

#[derive(Clone, Debug)]
struct Individual {
    chromosome: Vec<u8>,
    fitness: f32,
}

impl Individual {
    fn new(chromosome: Vec<u8>) -> Self {
        Individual {
            chromosome,
            fitness: f32::MAX,
        }
    }
}

fn decode_chromosome(chromosome: &[u8]) -> Vec<f32> {
    let mut x_values = Vec::with_capacity(DIMENSION);
    for i in 0..DIMENSION {
        let start = i * BITS_PER_DIMENSION;
        let end = start + BITS_PER_DIMENSION;
        let bits = &chromosome[start..end];
        let mut int_value = 0u32;
        for &bit in bits {
            int_value = (int_value << 1) | (bit as u32);
        }
        let max_int = (1u64 << BITS_PER_DIMENSION) - 1;
        let normalized = int_value as f32 / max_int as f32;
        x_values.push(X_MIN + normalized * (X_MAX - X_MIN));
    }
    x_values
}

fn fitness_function_f1(x: &[f32]) -> f32 {
    let mut sum = 0.0;
    for i in 0..x.len() {
        let coefficient = 10.0_f32.powi(i as i32);
        sum += coefficient * x[i].powi(2);
    }
    sum
}

fn evaluate_population(population: &mut Vec<Individual>) {
    for individual in population.iter_mut() {
        let x_values = decode_chromosome(&individual.chromosome);
        individual.fitness = fitness_function_f1(&x_values);
    }
}

fn tournament_selection<R: Rng>(population: &[Individual], rng: &mut R) -> Individual {
    let mut best: Option<&Individual> = None;
    for _ in 0..TOURNAMENT_SIZE {
        let idx = rng.random_range(0..population.len());
        let candidate = &population[idx];
        if best.is_none() || candidate.fitness < best.unwrap().fitness {
            best = Some(candidate);
        }
    }
    best.unwrap().clone()
}

fn crossover<R: Rng>(parent1: &Individual, parent2: &Individual, rng: &mut R) -> (Individual, Individual) {
    if rng.random::<f32>() > CROSSOVER_RATE {
        return (parent1.clone(), parent2.clone());
    }

    let len = parent1.chromosome.len();
    let mut crossover_points: Vec<usize> = (1..len).collect();
    crossover_points.shuffle(rng);
    crossover_points.truncate(NUM_CROSSOVER_POINTS);
    crossover_points.sort();

    let mut child1 = parent1.chromosome.clone();
    let mut child2 = parent2.chromosome.clone();
    let mut swap = false;
    let mut last_point = 0;

    for &point in &crossover_points {
        if swap {
            for i in last_point..point {
                std::mem::swap(&mut child1[i], &mut child2[i]);
            }
        }
        swap = !swap;
        last_point = point;
    }

    if swap {
        for i in last_point..len {
            std::mem::swap(&mut child1[i], &mut child2[i]);
        }
    }

    (Individual::new(child1), Individual::new(child2))
}

fn mutate<R: Rng>(individual: &mut Individual, rng: &mut R) {
    for bit in individual.chromosome.iter_mut() {
        if rng.random::<f32>() < MUTATION_RATE {
            *bit = 1 - *bit;
        }
    }
}

fn classical_ga() {
    let mut all_best = Vec::new();
    let mut all_generations = Vec::new();

    for run in 0..RUNS {
        let mut rng = rand::rng();


        let mut population: Vec<Individual> = (0..POPULATION_SIZE)
            .map(|_| {
                let chromosome: Vec<u8> = (0..CHROMOSOME_LENGTH)
                    .map(|_| rng.random_range(0..2))
                    .collect();
                Individual::new(chromosome)
            })
            .collect();

        evaluate_population(&mut population);

        let mut best_fitness = f32::MAX;
        let mut generations_without_improvement = 0;
        let mut gen_reached = 0;

        for generation in 0..MAX_GENERATIONS {
            let mut new_population = Vec::with_capacity(POPULATION_SIZE);

            while new_population.len() < POPULATION_SIZE {
                let parent1 = tournament_selection(&population, &mut rng);
                let parent2 = tournament_selection(&population, &mut rng);
                let (mut child1, mut child2) = crossover(&parent1, &parent2, &mut rng);
                mutate(&mut child1, &mut rng);
                mutate(&mut child2, &mut rng);
                new_population.push(child1);
                if new_population.len() < POPULATION_SIZE {
                    new_population.push(child2);
                }
            }

            population = new_population;
            evaluate_population(&mut population);

            let current_best = population
                .iter()
                .min_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap())
                .unwrap();

            if current_best.fitness < best_fitness {
                best_fitness = current_best.fitness;
                generations_without_improvement = 0;
            } else {
                generations_without_improvement += 1;
            }

            if generation > 1000 && generations_without_improvement >= STOP_COUNT || best_fitness < 1e-10 {
                gen_reached = generation;
                break;
            }
        }

        all_best.push(best_fitness);
        all_generations.push(gen_reached);

        println!("Run {}: Best = {:.6}, Generations = {}", run + 1, best_fitness, gen_reached);
    }


    let best_value = all_best.iter().cloned().fold(f32::INFINITY, f32::min);
    let worst_value = all_best.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mean_value = all_best.iter().sum::<f32>() / all_best.len() as f32;
    let std_dev = (all_best.iter().map(|&x| (x - mean_value).powi(2)).sum::<f32>() / all_best.len() as f32).sqrt();

    let all_distances: Vec<f32> = all_best.iter().map(|&x| (x - GLOBAL_MINIMUM).abs()).collect();
    let min_distance = all_distances.iter().cloned().fold(f32::INFINITY, f32::min);
    let max_distance = all_distances.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mean_distance = all_distances.iter().sum::<f32>() / all_distances.len() as f32;
    let std_distance = (all_distances.iter().map(|&x| (x - mean_distance).powi(2)).sum::<f32>() / all_distances.len() as f32).sqrt();

    let min_generations = *all_generations.iter().min().unwrap();
    let max_generations = *all_generations.iter().max().unwrap();
    let mean_generations = all_generations.iter().sum::<usize>() as f32 / all_generations.len() as f32;
    let std_generations = (
        all_generations.iter().map(|&x| (x as f32 - mean_generations).powi(2)).sum::<f32>()
        / all_generations.len() as f32
    ).sqrt();

    println!("\n================ Final Metrics (F1) ================");
    println!("Best Value       : {:.6}", best_value);
    println!("Worst Value      : {:.6}", worst_value);
    println!("Mean Value       : {:.6}", mean_value);
    println!("Std. Value       : {:.6}", std_dev);
    println!("Min Distance     : {:.6}", min_distance);
    println!("Max Distance     : {:.6}", max_distance);
    println!("Mean Distance    : {:.6}", mean_distance);
    println!("Std. Distance    : {:.6}", std_distance);
    println!("Min Generations  : {}", min_generations);
    println!("Max Generations  : {}", max_generations);
    println!("Mean Generations : {:.2}", mean_generations);
    println!("Std. Generations : {:.2}", std_generations);
    println!("====================================================\n");
}

fn main() {
    println!("Running Classical GA - F1 (30 Runs, Full Stats)");
    classical_ga();
}
