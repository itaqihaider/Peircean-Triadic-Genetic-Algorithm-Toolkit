extern crate triadic_rust;
use triadic_rust::data_types::t_f32::TF32;
use triadic_rust::data_types::t_u8::TU8;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::operators::triadic_op::TriadicLogicalOp;
use triadic_rust::t_enum::Degree;

use rand::Rng;
use rand::seq::SliceRandom;
use std::fmt;
use std::io::{self, Write};


#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BenchmarkFunction {
    F1Sphere,
    F2Rosenbrock,
    F3Rastrigin,
    F4Schwefel,
}

#[derive(Clone)]
pub struct FunctionConfig {
    pub function_type: BenchmarkFunction,
    pub dimensions: usize,
    pub x_min: f32,
    pub x_max: f32,
    pub global_optimum: f32,
    pub bits_per_dimension: usize,
}

impl FunctionConfig {
    pub fn get_function_name(&self) -> &str {
        match self.function_type {
            BenchmarkFunction::F1Sphere => "Sphere",
            BenchmarkFunction::F2Rosenbrock => "Rosenbrock",
            BenchmarkFunction::F3Rastrigin => "Rastrigin",
            BenchmarkFunction::F4Schwefel => "Schwefel",
        }
    }

    pub fn from_selection(func: BenchmarkFunction) -> Self {
        match func {
            BenchmarkFunction::F1Sphere => FunctionConfig {
                function_type: func,
                dimensions: 5,
                x_min: -10.0,
                x_max: 10.0,
                global_optimum: 0.0,
                bits_per_dimension: 32,
            },
            BenchmarkFunction::F2Rosenbrock => FunctionConfig {
                function_type: func,
                dimensions: 2,
                x_min: -1.5,
                x_max: 1.5,
                global_optimum: 0.0,
                bits_per_dimension: 32,
            },
            BenchmarkFunction::F3Rastrigin => FunctionConfig {
                function_type: func,
                dimensions: 100,
                x_min: -5.12,
                x_max: 5.12,
                global_optimum: 0.0,
                bits_per_dimension: 32,
            },
            BenchmarkFunction::F4Schwefel => FunctionConfig {
                function_type: func,
                dimensions: 30,
                x_min: -500.0,
                x_max: 500.0,
                global_optimum: -12569.4537,
                bits_per_dimension: 32,
            },
        }
    }

    pub fn chromosome_length(&self) -> usize {
        self.dimensions * self.bits_per_dimension
    }
}


const POPULATION_SIZE: usize = 200;
const CROSSOVER_RATE: f32 = 0.7;
const BASE_MUTATION_RATE: f32 = 0.2;
const CROSSOVER_POINTS: usize = 2;
const MAX_GENERATIONS: usize = 10000;
const STOP_COUNT: usize = 500;


const EXCELLENT_FITNESS: f32 = 1e-8;
const GOOD_FITNESS: f32 = 1e-4;
const POOR_FITNESS: f32 = 1e-2;


const X_BOUNDARY_TOLERANCE: f32 = 0.01;


const BASE_CLUSTER_RADIUS: f32 = 3.0;
const MIN_CLUSTER_RADIUS: f32 = 0.5;
const MAX_CLUSTER_RADIUS: f32 = 10.0;


const RUNS: usize = 50;


fn select_benchmark_function() -> BenchmarkFunction {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║        SELECT BENCHMARK FUNCTION FOR OPTIMIZATION                ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    println!("Available Benchmark Functions:");
    println!("═══════════════════════════════════════════════════════════════════");
    println!("  1. F1 - Sphere Function");
    println!("     Formula: f(x) = Σ(10^(i-1) * xi²)");
    println!("     Dimensions: 5 | Range: [-10, 10] | Global Min: 0");
    println!();
    println!("  2. F2 - Rosenbrock Function");
    println!("     Formula: f(x) = 100(x₂-x₁²)² + (1-x₁)²");
    println!("     Dimensions: 2 | Range: [-1.5, 1.5] | Global Min: 0");
    println!();
    println!("  3. F3 - Rastrigin Function");
    println!("     Formula: f(x) = n + Σ(xi² - cos(2πxi))");
    println!("     Dimensions: 100 | Range: [-5.12, 5.12] | Global Min: 0");
    println!();
    println!("  4. F4 - Schwefel Function");
    println!("     Formula: f(x) = Σ(-xi * sin(√|xi|))");
    println!("     Dimensions: 30 | Range: [-500, 500] | Global Min: -12569.4537");
    println!("═══════════════════════════════════════════════════════════════════\n");

    loop {
        print!("Enter your choice (1-4): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(1) => return BenchmarkFunction::F1Sphere,
            Ok(2) => return BenchmarkFunction::F2Rosenbrock,
            Ok(3) => return BenchmarkFunction::F3Rastrigin,
            Ok(4) => return BenchmarkFunction::F4Schwefel,
            _ => println!("❌ Invalid input! Please enter 1, 2, 3, or 4.\n"),
        }
    }
}
const TARGET_FITNESS: f32 = 0.00001;


#[derive(Clone, Debug, PartialEq)]
pub enum PoolCategory {
    True,
    Limit,
    False,
}

impl fmt::Display for PoolCategory {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PoolCategory::True => write!(f, "TRUE"),
            PoolCategory::Limit => write!(f, "LIMIT"),
            PoolCategory::False => write!(f, "FALSE"),
        }
    }
}

#[derive(Clone)]
pub struct TIndividual {
    pub chromosome: Vec<TU8>,
    pub fitness: TF32,
    pub decoded_x: Vec<TF32>,
    pub category: PoolCategory,
    pub generation_created: usize,
}

impl TIndividual {

    pub fn new_random(rng: &mut impl Rng, generation: usize, config: &FunctionConfig) -> Self {
        let chromosome_length = config.chromosome_length();
        let chromosome: Vec<TU8> = (0..chromosome_length)
            .map(|_| {
                let bit = if rng.gen::<bool>() { 1 } else { 0 };


                let rand_val = rng.gen::<f32>();
                let degree = if rand_val < 0.33 {
                    Degree::T
                } else if rand_val < 0.66 {
                    Degree::L
                } else {
                    Degree::F
                };

                TU8::new(bit, Triadic::new(degree))
            })
            .collect();

        let mut individual = TIndividual {
            chromosome,
            fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
            decoded_x: Vec::new(),
            category: PoolCategory::Limit,
            generation_created: generation,
        };

        individual.evaluate_fitness(config);
        individual
    }


    fn decode(&mut self, config: &FunctionConfig) {
        self.decoded_x = decode_chromosome_triadic(&self.chromosome, config);
    }


    pub fn evaluate_fitness(&mut self, config: &FunctionConfig) {

        self.decode(config);
        self.fitness = evaluate_fitness(&self.decoded_x, config.function_type);

    }


    pub fn classify(&mut self, pop_stats: &PopulationStatistics) {
        let fitness_val = self.fitness.get_value();
        let fitness_degree = self.fitness.get_degree().get_value();


        if fitness_val < EXCELLENT_FITNESS && pop_stats.best_fitness < GOOD_FITNESS {
            self.category = PoolCategory::True;
            return;
        }


        let fitness_range = pop_stats.worst_fitness - pop_stats.best_fitness;

        const MIN_FITNESS_RANGE: f32 = 1e-15;

        if fitness_range > MIN_FITNESS_RANGE {
            let fitness_percentile = (fitness_val - pop_stats.best_fitness) / fitness_range;

            if fitness_percentile < 0.3 {


                self.category = PoolCategory::True;
                return;
            } else if fitness_percentile < 0.7 {


                self.category = PoolCategory::Limit;
                return;
            } else {

                match fitness_degree {
                    Degree::T => {

                        self.category = PoolCategory::Limit;
                        return;
                    }
                    Degree::F | Degree::L => {
                        self.category = PoolCategory::False;
                        return;
                    }
                }
            }
        } else {


            if fitness_val < EXCELLENT_FITNESS {

                self.category = PoolCategory::True;
                return;
            }

            match fitness_degree {
                Degree::F => {
                    self.category = PoolCategory::False;
                    return;
                }
                Degree::L => {
                    self.category = PoolCategory::Limit;
                    return;
                }
                Degree::T => {
                    self.category = PoolCategory::True;
                    return;
                }
            }
        }


        if fitness_val > POOR_FITNESS {
            self.category = PoolCategory::False;
            return;
        }


        for x in &self.decoded_x {
            match x.get_degree().get_value() {
                Degree::F => {

                    if matches!(self.category, PoolCategory::True) {
                        self.category = PoolCategory::Limit;
                    } else if matches!(self.category, PoolCategory::Limit) {
                        self.category = PoolCategory::False;
                    }
                }
                Degree::L => {

                    if matches!(self.category, PoolCategory::True) {
                        self.category = PoolCategory::Limit;
                    }
                }
                Degree::T => {


                }
            }
        }
    }
}

#[derive(Clone)]
pub struct TCluster {
    pub center_chromosome: Vec<TU8>,
    pub members: Vec<TIndividual>,
    pub average_fitness: f32,
    pub dominant_degree: Degree,
}

impl TCluster {
    fn calculate_statistics(&mut self) {
        if self.members.is_empty() {
            return;
        }


        let sum: f32 = self.members.iter().map(|ind| ind.fitness.get_value()).sum();
        self.average_fitness = sum / self.members.len() as f32;


        let mut t_count = 0;
        let mut l_count = 0;
        let mut f_count = 0;

        for ind in &self.members {
            match ind.fitness.get_degree().get_value() {
                Degree::T => t_count += 1,
                Degree::L => l_count += 1,
                Degree::F => f_count += 1,
            }
        }

        self.dominant_degree = if t_count >= l_count && t_count >= f_count {
            Degree::T
        } else if l_count >= f_count {
            Degree::L
        } else {
            Degree::F
        };
    }
}

#[derive(Clone)]
pub struct PopulationStatistics {
    pub mean: f32,
    pub std_dev: f32,
    pub best_fitness: f32,
    pub worst_fitness: f32,
    pub count_true: usize,
    pub count_limit: usize,
    pub count_false: usize,
}

impl PopulationStatistics {
    pub fn new() -> Self {
        PopulationStatistics {
            mean: 0.0,
            std_dev: 0.0,
            best_fitness: f32::MAX,
            worst_fitness: f32::MIN,
            count_true: 0,
            count_limit: 0,
            count_false: 0,
        }
    }


    pub fn calculate(population: &[TIndividual]) -> Self {
        let mut stats = PopulationStatistics::new();


        let all_fitness: Vec<f32> = population
            .iter()
            .map(|ind| ind.fitness.get_value())
            .collect();

        if all_fitness.is_empty() {
            return stats;
        }


        stats.mean = all_fitness.iter().sum::<f32>() / all_fitness.len() as f32;


        let variance: f32 = all_fitness
            .iter()
            .map(|&f| (f - stats.mean).powi(2))
            .sum::<f32>() / all_fitness.len() as f32;
        stats.std_dev = variance.sqrt();


        stats.best_fitness = all_fitness.iter().cloned().fold(f32::INFINITY, f32::min);
        stats.worst_fitness = all_fitness.iter().cloned().fold(f32::NEG_INFINITY, f32::max);


        for ind in population {
            match ind.category {
                PoolCategory::True => stats.count_true += 1,
                PoolCategory::Limit => stats.count_limit += 1,
                PoolCategory::False => stats.count_false += 1,
            }
        }

        stats
    }
}


#[derive(Clone, Debug)]
pub struct TriadicDistance {
    pub bit_distance: f32,
    pub degree_distance: f32,
    pub total_distance: f32,
}

impl TriadicDistance {
    fn calculate(a: &[TU8], b: &[TU8]) -> Self {
        let mut bit_diff = 0.0;
        let mut degree_diff = 0.0;

        for (bit_a, bit_b) in a.iter().zip(b.iter()) {
            if bit_a.get_value() != bit_b.get_value() {
                bit_diff += 1.0;
            }

            if bit_a.get_degree().get_value() != bit_b.get_degree().get_value() {
                degree_diff += 1.0;
            }
        }


        let total = bit_diff + (0.5 * degree_diff);

        TriadicDistance {
            bit_distance: bit_diff,
            degree_distance: degree_diff,
            total_distance: total,
        }
    }
}

pub struct PoolWithClusters {
    pub individuals: Vec<TIndividual>,
    pub clusters: Vec<TCluster>,
    pub category: PoolCategory,
    pub cluster_radius: f32,
}

impl PoolWithClusters {
    fn new(category: PoolCategory) -> Self {
        PoolWithClusters {
            individuals: Vec::new(),
            clusters: Vec::new(),
            category,
            cluster_radius: BASE_CLUSTER_RADIUS,
        }
    }


    fn perform_clustering(&mut self) {
        self.clusters.clear();
        let mut remaining = self.individuals.clone();

        while !remaining.is_empty() {

            let center_idx = remaining.iter()
                .enumerate()
                .min_by(|a, b| {
                    a.1.fitness.get_value()
                        .partial_cmp(&b.1.fitness.get_value())
                        .unwrap()
                })
                .map(|(i, _)| i)
                .unwrap();

            let center = remaining.remove(center_idx);
            let mut cluster_members = vec![center.clone()];
            let mut to_remove = Vec::new();


            for (i, individual) in remaining.iter().enumerate() {
                let distance = TriadicDistance::calculate(
                    &center.chromosome,
                    &individual.chromosome,
                );

                if distance.total_distance <= self.cluster_radius {
                    cluster_members.push(individual.clone());
                    to_remove.push(i);
                }
            }


            for &i in to_remove.iter().rev() {
                remaining.remove(i);
            }

            let mut cluster = TCluster {
                center_chromosome: center.chromosome.clone(),
                members: cluster_members,
                average_fitness: 0.0,
                dominant_degree: Degree::L,
            };
            cluster.calculate_statistics();
            self.clusters.push(cluster);
        }
    }


    fn get_mutation_rate(&self) -> f32 {
        match self.category {
            PoolCategory::True => 0.02,
            PoolCategory::Limit => 0.1,
            PoolCategory::False => 0.98,
        }
    }
}

pub struct TriadicPeirceanGA {
    pub true_pool: PoolWithClusters,
    pub limit_pool: PoolWithClusters,
    pub false_pool: PoolWithClusters,
    pub generation: usize,
    pub best_ever: Option<TIndividual>,
    pub stagnation_count: usize,
    pub config: FunctionConfig,
}

impl TriadicPeirceanGA {
    pub fn new(config: FunctionConfig) -> Self {
        TriadicPeirceanGA {
            true_pool: PoolWithClusters::new(PoolCategory::True),
            limit_pool: PoolWithClusters::new(PoolCategory::Limit),
            false_pool: PoolWithClusters::new(PoolCategory::False),
            generation: 0,
            best_ever: None,
            stagnation_count: 0,
            config,
        }
    }

    pub fn reset(&mut self) {
        self.true_pool = PoolWithClusters::new(PoolCategory::True);
        self.limit_pool = PoolWithClusters::new(PoolCategory::Limit);
        self.false_pool = PoolWithClusters::new(PoolCategory::False);
        self.generation = 0;
        self.best_ever = None;
        self.stagnation_count = 0;
    }


    pub fn initialize(&mut self, rng: &mut impl Rng) {
        let mut population = Vec::new();

        for _ in 0..POPULATION_SIZE {
            let mut individual = TIndividual::new_random(rng, 0, &self.config);
            individual.category = PoolCategory::Limit;
            population.push(individual);
        }


        let pop_stats = PopulationStatistics::calculate(&population);


        self.true_pool.individuals.clear();
        self.limit_pool.individuals.clear();
        self.false_pool.individuals.clear();


        for mut ind in population {
            ind.classify(&pop_stats);
            self.assign_to_pool(ind);
        }

        self.update_best();
    }


    fn assign_to_pool(&mut self, individual: TIndividual) {
        match individual.category {
            PoolCategory::True => self.true_pool.individuals.push(individual),
            PoolCategory::Limit => self.limit_pool.individuals.push(individual),
            PoolCategory::False => self.false_pool.individuals.push(individual),
        }
    }


    pub fn true_pool_best_fitness(&self) -> f32 {
        self.true_pool
            .individuals
            .iter()
            .map(|ind| ind.fitness.get_value())
            .fold(f32::INFINITY, f32::min)
    }


    pub fn phase1_snapshot(&self) -> (f32, Vec<TIndividual>) {
        (
            self.true_pool_best_fitness(),
            self.limit_pool.individuals.clone(),
        )
    }


    pub fn run_phase2_promoted(
        &mut self,
        promoted: Vec<TIndividual>,
        rng: &mut impl Rng,
    ) -> f32 {
        if promoted.is_empty() {
            return self.true_pool_best_fitness();
        }

        let phase1_best = self.true_pool_best_fitness();
        let mut best = phase1_best;
        let p2_gens = (MAX_GENERATIONS / 2).max(50);
        let mut cohort = promoted;

        while cohort.len() < POPULATION_SIZE / 4 {
            cohort.push(TIndividual::new_random(rng, self.generation, &self.config));
        }

        for _ in 0..p2_gens {
            self.true_pool.individuals.clear();
            self.limit_pool.individuals.clear();
            self.false_pool.individuals.clear();

            for mut ind in cohort.drain(..) {
                ind.category = PoolCategory::True;
                for bit in ind.chromosome.iter_mut() {
                    bit.set_degree(Triadic::new(Degree::T));
                }
                ind.evaluate_fitness(&self.config);
                self.true_pool.individuals.push(ind);
            }

            if self.true_pool.individuals.is_empty() {
                break;
            }

            self.evolve(rng);

            let pool_best = self.true_pool_best_fitness();
            if pool_best < best {
                best = pool_best;
            }

            cohort = self
                .true_pool
                .individuals
                .drain(..)
                .chain(self.limit_pool.individuals.drain(..))
                .chain(self.false_pool.individuals.drain(..))
                .collect();

            cohort.sort_by(|a, b| {
                a.fitness
                    .get_value()
                    .partial_cmp(&b.fitness.get_value())
                    .unwrap()
            });
            cohort.truncate(POPULATION_SIZE);
        }

        best
    }


    fn update_best(&mut self) {

        if let Some(best_individual) = self.true_pool.individuals
            .iter()
            .min_by(|a, b| {
                a.fitness.get_value()
                    .partial_cmp(&b.fitness.get_value())
                    .unwrap()
            })
        {
            let improved = match &self.best_ever {
                None => true,
                Some(current_best) => {
                    best_individual.fitness.get_value() < current_best.fitness.get_value()
                }
            };

            if improved {
                self.best_ever = Some((*best_individual).clone());
                self.stagnation_count = 0;
            } else {
                self.stagnation_count += 1;
            }
        } else {

            self.stagnation_count += 1;
        }
    }


    fn tune_parameters(&mut self) {
        let total = self.true_pool.individuals.len()
            + self.limit_pool.individuals.len()
            + self.false_pool.individuals.len();

        if total == 0 {
            return;
        }

        let true_percent = self.true_pool.individuals.len() as f32 / total as f32;
        let limit_percent = self.limit_pool.individuals.len() as f32 / total as f32;


        if true_percent > 0.6 {

            self.true_pool.cluster_radius *= 0.95;
            self.limit_pool.cluster_radius *= 0.9;
        } else if limit_percent > 0.5 {

            self.limit_pool.cluster_radius *= 1.05;
        }


        self.true_pool.cluster_radius = self.true_pool.cluster_radius
            .max(MIN_CLUSTER_RADIUS)
            .min(MAX_CLUSTER_RADIUS);
        self.limit_pool.cluster_radius = self.limit_pool.cluster_radius
            .max(MIN_CLUSTER_RADIUS)
            .min(MAX_CLUSTER_RADIUS);
        self.false_pool.cluster_radius = self.false_pool.cluster_radius
            .max(MIN_CLUSTER_RADIUS)
            .min(MAX_CLUSTER_RADIUS);


        let true_clusters = self.true_pool.clusters.len();
        if true_clusters < 2 {
            self.true_pool.cluster_radius *= 0.95;
        } else if true_clusters > 6 {
            self.true_pool.cluster_radius *= 1.05;
        }
    }


    pub fn cluster_all_pools(&mut self) {
        if !self.true_pool.individuals.is_empty() {
            self.true_pool.perform_clustering();
        }
        if !self.limit_pool.individuals.is_empty() {
            self.limit_pool.perform_clustering();
        }
        if !self.false_pool.individuals.is_empty() {
            self.false_pool.perform_clustering();
        }
    }


    fn evolve_cluster(&self, cluster: &TCluster, pool_category: &PoolCategory, rng: &mut impl Rng) -> (Vec<TIndividual>, TIndividual) {
        let cluster_size = cluster.members.len();

        if cluster_size == 0 {
            let ind = TIndividual::new_random(rng, self.generation, &self.config);
            return (vec![ind.clone()], ind);
        }


        let mutation_rate = match pool_category {
            PoolCategory::True => 0.02,
            PoolCategory::Limit => 0.1,
            PoolCategory::False => 0.98,
        };


        let offspring_count = (cluster_size as f32 * 0.5).max(2.0) as usize;
        let mut offspring = Vec::new();

        for _ in 0..offspring_count {
            if rng.gen::<f32>() < CROSSOVER_RATE {
                let p1_idx = rng.gen_range(0..cluster_size);
                let p2_idx = rng.gen_range(0..cluster_size);

                let child = crossover_triadic(
                    &cluster.members[p1_idx],
                    &cluster.members[p2_idx],
                    rng,
                    self.generation,
                    &self.config,
                );

                let mutated = mutate_triadic(&child, mutation_rate, rng, &self.config);
                offspring.push(mutated);
            } else {
                let parent_idx = rng.gen_range(0..cluster_size);
                let mutated = mutate_triadic(&cluster.members[parent_idx], mutation_rate, rng, &self.config);
                offspring.push(mutated);
            }
        }


        offspring.sort_by(|a, b| {
            a.fitness.get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });

        let best = offspring.first().cloned().unwrap_or_else(|| {

            let mut rng = rand::thread_rng();
            TIndividual::new_random(&mut rng, self.generation, &self.config)
        });
        (offspring, best)
    }


    fn cross_pool_evolution(&self, champions: &[(TIndividual, PoolCategory)], rng: &mut impl Rng) -> Vec<TIndividual> {
        if champions.len() < 2 {
            return champions.iter().map(|(ind, _)| ind.clone()).collect();
        }

        let mut new_champions = Vec::new();

        for _ in 0..champions.len() {
            let do_crossover = rng.gen::<f32>();
            if do_crossover < CROSSOVER_RATE {
                let idx1 = rng.gen_range(0..champions.len());
                let idx2 = rng.gen_range(0..champions.len());


                let child = crossover_triadic(
                    &champions[idx1].0,
                    &champions[idx2].0,
                    rng,
                    self.generation,
                    &self.config,
                );


                let mutation_rate = match (&champions[idx1].1, &champions[idx2].1) {
                    (PoolCategory::True, PoolCategory::True) => 0.02,
                    (PoolCategory::False, PoolCategory::False) => 0.98,
                    _ => 0.1,
                };

                let mutated = mutate_triadic(&child, mutation_rate, rng, &self.config);
                new_champions.push(mutated);
            } else {
                let idx = rng.gen_range(0..champions.len());
                let mutation_rate = match champions[idx].1 {
                    PoolCategory::True => 0.02,
                    PoolCategory::Limit => 0.1,
                    PoolCategory::False => 0.98,
                };
                let mutated = mutate_triadic(&champions[idx].0, mutation_rate, rng, &self.config);
                new_champions.push(mutated);
            }
        }


        let mut combined: Vec<TIndividual> = champions.iter()
            .map(|(ind, _)| ind.clone())
            .collect();
        combined.extend(new_champions);
        combined.sort_by(|a, b| {
            a.fitness.get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });

        combined.into_iter().take(champions.len()).collect()
    }


    pub fn evolve(&mut self, rng: &mut impl Rng) {
        self.generation += 1;


        self.cluster_all_pools();


        let mut all_offspring = Vec::new();
        let mut all_champions = Vec::new();


        for cluster in &self.true_pool.clusters {
            let (offspring, champion) = self.evolve_cluster(cluster, &PoolCategory::True, rng);
            all_offspring.extend(offspring);
            all_champions.push((champion, PoolCategory::True));
        }


        for cluster in &self.limit_pool.clusters {
            let (offspring, champion) = self.evolve_cluster(cluster, &PoolCategory::Limit, rng);
            all_offspring.extend(offspring);
            all_champions.push((champion, PoolCategory::Limit));
        }


        for cluster in &self.false_pool.clusters {
            let (offspring, champion) = self.evolve_cluster(cluster, &PoolCategory::False, rng);
            all_offspring.extend(offspring);
            all_champions.push((champion, PoolCategory::False));
        }


        let evolved_champions = self.cross_pool_evolution(&all_champions, rng);


        let num_random = (POPULATION_SIZE as f32 * 0.05) as usize;
        let mut new_randoms = Vec::new();
        for _ in 0..num_random {
            new_randoms.push(TIndividual::new_random(rng, self.generation, &self.config));
        }


        self.true_pool.individuals.clear();
        self.limit_pool.individuals.clear();
        self.false_pool.individuals.clear();


        let mut next_pop = Vec::new();
        next_pop.extend(all_offspring);
        next_pop.extend(evolved_champions);
        next_pop.extend(new_randoms);


        next_pop.sort_by(|a, b| {
            a.fitness.get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        next_pop.truncate(POPULATION_SIZE);


        let pop_stats = PopulationStatistics::calculate(&next_pop);


        self.true_pool.individuals.clear();
        self.limit_pool.individuals.clear();
        self.false_pool.individuals.clear();


        for mut ind in next_pop {
            ind.classify(&pop_stats);
            self.assign_to_pool(ind);
        }


        self.update_best();
        self.tune_parameters();
    }

    fn get_total_population(&self) -> usize {
        self.true_pool.individuals.len()
            + self.limit_pool.individuals.len()
            + self.false_pool.individuals.len()
    }


    pub fn has_converged(&self) -> bool {


        if let Some(ref best) = self.best_ever {
            if best.fitness.get_value() < 1e-10 {
                return true;
            }
        }


        if self.generation > 1000 && self.stagnation_count >= STOP_COUNT {

            if let Some(ref best) = self.best_ever {
                return best.fitness.get_value() < 1e-5;
            }
        }


        if self.generation >= MAX_GENERATIONS {
            return true;
        }


        if let Some(ref best) = self.best_ever {
            if best.fitness.get_value() <= TARGET_FITNESS {
                return true;
            }
        }

        false
    }

    pub fn get_pool_statistics(&self) -> (usize, usize, usize, usize) {
        let true_count = self.true_pool.individuals.len();
        let limit_count = self.limit_pool.individuals.len();
        let false_count = self.false_pool.individuals.len();
        let total_clusters = self.true_pool.clusters.len()
            + self.limit_pool.clusters.len()
            + self.false_pool.clusters.len();

        (true_count, limit_count, false_count, total_clusters)
    }
}


fn decode_chromosome_triadic(chromosome: &[TU8], config: &FunctionConfig) -> Vec<TF32> {
    let mut x_values = Vec::with_capacity(config.dimensions);

    for dim in 0..config.dimensions {
        let start = dim * config.bits_per_dimension;
        let end = start + config.bits_per_dimension;
        let bits = &chromosome[start..end];

        let mut int_value_u32 = 0u32;
        let mut has_limit = false;
        let mut has_false = false;

        for bit in bits.iter() {
            let bit_degree = bit.get_degree().get_value();
            let bit_val = bit.get_value();

            match bit_degree {
                Degree::F => has_false = true,
                Degree::L => has_limit = true,
                Degree::T => {}
            }

            int_value_u32 = (int_value_u32 << 1) | (bit_val as u32);
        }

        let result_degree = if has_false {
            Degree::F
        } else if has_limit {
            Degree::L
        } else {
            Degree::T
        };

        let max_int = (1u64 << config.bits_per_dimension) - 1;
        let normalized = int_value_u32 as f32 / max_int as f32;
        let scaled_value = config.x_min + normalized * (config.x_max - config.x_min);

        x_values.push(TF32::new(scaled_value, Triadic::new(result_degree)));
    }

    x_values
}


fn fitness_function_sphere_triadic(x: &[TF32]) -> TF32 {
    let mut sum_f32 = 0.0_f32;
    let mut has_limit = false;
    let mut has_false = false;

    for x_i in x.iter() {
        let x_val = x_i.get_value();
        let x_degree = x_i.get_degree().get_value();

        match x_degree {
            Degree::L => has_limit = true,
            Degree::F => has_false = true,
            Degree::T => {}
        }

        sum_f32 += x_val * x_val;
    }

    let result_degree = if has_false {
        Degree::F
    } else if has_limit {
        Degree::L
    } else {
        Degree::T
    };

    TF32::new(sum_f32, Triadic::new(result_degree))
}


fn fitness_f1_sphere(x: &[TF32]) -> TF32 {
    let mut sum_f32 = 0.0_f32;
    let mut has_limit = false;
    let mut has_false = false;

    for (i, x_i) in x.iter().enumerate() {
        let x_val = x_i.get_value();
        let x_degree = x_i.get_degree().get_value();

        match x_degree {
            Degree::L => has_limit = true,
            Degree::F => has_false = true,
            Degree::T => {}
        }

        let coefficient = 10.0_f32.powi(i as i32);
        sum_f32 += coefficient * x_val * x_val;
    }

    let result_degree = if has_false {
        Degree::F
    } else if has_limit {
        Degree::L
    } else {
        Degree::T
    };

    TF32::new(sum_f32, Triadic::new(result_degree))
}


fn fitness_f2_rosenbrock(x: &[TF32]) -> TF32 {
    if x.len() < 2 {
        return TF32::new(f32::MAX, Triadic::new(Degree::F));
    }

    let x1_val = x[0].get_value();
    let x2_val = x[1].get_value();

    let x1_degree = x[0].get_degree().get_value();
    let x2_degree = x[1].get_degree().get_value();

    let term1 = 100.0 * (x2_val - x1_val * x1_val).powi(2);
    let term2 = (1.0 - x1_val).powi(2);
    let result = term1 + term2;

    let result_degree = match (x1_degree, x2_degree) {
        (Degree::F, _) | (_, Degree::F) => Degree::F,
        (Degree::L, _) | (_, Degree::L) => Degree::L,
        _ => Degree::T,
    };

    TF32::new(result, Triadic::new(result_degree))
}


fn fitness_f3_rastrigin(x: &[TF32]) -> TF32 {
    let n = x.len() as f32;
    let mut sum_f32 = n;
    let mut has_limit = false;
    let mut has_false = false;

    use std::f32::consts::PI;

    for x_i in x.iter() {
        let x_val = x_i.get_value();
        let x_degree = x_i.get_degree().get_value();

        match x_degree {
            Degree::L => has_limit = true,
            Degree::F => has_false = true,
            Degree::T => {}
        }

        sum_f32 += x_val * x_val - (2.0 * PI * x_val).cos();
    }

    let result_degree = if has_false {
        Degree::F
    } else if has_limit {
        Degree::L
    } else {
        Degree::T
    };

    TF32::new(sum_f32, Triadic::new(result_degree))
}


fn fitness_f4_schwefel(x: &[TF32]) -> TF32 {
    let mut sum_f32 = 0.0_f32;
    let mut has_limit = false;
    let mut has_false = false;

    for x_i in x.iter() {
        let x_val = x_i.get_value();
        let x_degree = x_i.get_degree().get_value();

        match x_degree {
            Degree::L => has_limit = true,
            Degree::F => has_false = true,
            Degree::T => {}
        }

        sum_f32 += -x_val * x_val.abs().sqrt().sin();
    }

    let result_degree = if has_false {
        Degree::F
    } else if has_limit {
        Degree::L
    } else {
        Degree::T
    };

    TF32::new(sum_f32, Triadic::new(result_degree))
}


fn evaluate_fitness(x: &[TF32], function_type: BenchmarkFunction) -> TF32 {
    match function_type {
        BenchmarkFunction::F1Sphere => fitness_f1_sphere(x),
        BenchmarkFunction::F2Rosenbrock => fitness_f2_rosenbrock(x),
        BenchmarkFunction::F3Rastrigin => fitness_f3_rastrigin(x),
        BenchmarkFunction::F4Schwefel => fitness_f4_schwefel(x),
    }
}


fn crossover_triadic(
    parent1: &TIndividual,
    parent2: &TIndividual,
    rng: &mut impl Rng,
    generation: usize,
    config: &FunctionConfig,
) -> TIndividual {
    let len = parent1.chromosome.len();

    let mut points: Vec<usize> = (1..len).collect();
    points.shuffle(rng);
    points.truncate(CROSSOVER_POINTS);
    points.sort();

    let mut child_chrom = Vec::new();
    let mut swap = false;
    let mut last_point = 0;

    for &point in &points {
        for i in last_point..point {
            let (p1_bit, p2_bit) = if !swap {
                (&parent1.chromosome[i], &parent2.chromosome[i])
            } else {
                (&parent2.chromosome[i], &parent1.chromosome[i])
            };

            let child_val = p1_bit.get_value();
            let child_degree = p1_bit.tand(*p2_bit);

            child_chrom.push(TU8::new(child_val, child_degree));
        }
        swap = !swap;
        last_point = point;
    }

    for i in last_point..len {
        let (p1_bit, p2_bit) = if !swap {
            (&parent1.chromosome[i], &parent2.chromosome[i])
        } else {
            (&parent2.chromosome[i], &parent1.chromosome[i])
        };

        let child_val = p1_bit.get_value();
        let child_degree = p1_bit.tand(*p2_bit);

        child_chrom.push(TU8::new(child_val, child_degree));
    }

    let mut child = TIndividual {
        chromosome: child_chrom,
        fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
        decoded_x: Vec::new(),
        category: PoolCategory::Limit,
        generation_created: generation,
    };

    child.evaluate_fitness(config);
    child
}


fn mutate_triadic(individual: &TIndividual, mutation_rate: f32, rng: &mut impl Rng, config: &FunctionConfig) -> TIndividual {
    let mut mutated_chrom = individual.chromosome.clone();

    for bit in mutated_chrom.iter_mut() {
        let should_mutate = rng.gen::<f32>();
        if should_mutate < mutation_rate {
            let current_val = bit.get_value();
            let new_val = if current_val == 0 { 1 } else { 0 };

            let rand_val = rng.gen::<f32>();
            let new_degree = if rand_val < 0.33 {
                Degree::T
            } else if rand_val < 0.66 {
                Degree::L
            } else {
                Degree::F
            };

            *bit = TU8::new(new_val, Triadic::new(new_degree));
        }
    }

    let mut mutated = TIndividual {
        chromosome: mutated_chrom,
        fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
        decoded_x: Vec::new(),
        category: individual.category.clone(),
        generation_created: individual.generation_created,
    };

    mutated.evaluate_fitness(config);
    mutated
}


fn build_promoted_from_limit(
    limit: &[TIndividual],
    true_percent: u8,
    config: &FunctionConfig,
    rng: &mut impl Rng,
) -> (Vec<TIndividual>, usize, usize) {
    let n = limit.len();
    if n == 0 {
        return (Vec::new(), 0, 0);
    }
    let true_count = ((n as f32) * (true_percent as f32 / 100.0)).round() as usize;
    let true_count = true_count.min(n);
    let false_count = n - true_count;

    let picked = benchmark_common::pick_promoted_indices(n, true_percent, rng);
    let set: std::collections::HashSet<usize> = picked.into_iter().collect();

    let promoted: Vec<TIndividual> = limit
        .iter()
        .enumerate()
        .filter_map(|(i, ind)| {
            if set.contains(&i) {
                let mut p = ind.clone();
                for bit in p.chromosome.iter_mut() {
                    bit.set_degree(Triadic::new(Degree::T));
                }
                p.category = PoolCategory::True;
                p.evaluate_fitness(config);
                Some(p)
            } else {
                None
            }
        })
        .collect();
    (promoted, true_count, false_count)
}


fn show_interactive_menu(ga: &TriadicPeirceanGA) -> i32 {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║           LIMIT CHROMOSOME MANAGEMENT MENU                       ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    println!("Current Population Status:");
    println!("  ✓ TRUE Pool:  {} chromosomes (high-quality solutions)", ga.true_pool.individuals.len());
    println!("  ⧗ LIMIT Pool: {} chromosomes (uncertain solutions)", ga.limit_pool.individuals.len());
    println!("  ✗ FALSE Pool: {} chromosomes (poor solutions)\n", ga.false_pool.individuals.len());

    println!("═══════════════════════════════════════════════════════════════════");
    println!("What would you like to do with LIMIT chromosomes?");
    println!("═══════════════════════════════════════════════════════════════════");
    println!("  1. Convert ALL LIMIT → TRUE (and continue evolution)");
    println!("  2. Convert ALL LIMIT → FALSE (discard them)");
    println!("  3. Convert X% LIMIT → TRUE, remaining → FALSE");
    println!("  4. Exit program");
    println!("═══════════════════════════════════════════════════════════════════\n");

    loop {
        print!("Enter your choice (1-4): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<i32>() {
            Ok(choice) if (1..=4).contains(&choice) => return choice,
            _ => println!("❌ Invalid input! Please enter 1, 2, 3, or 4."),
        }
    }
}


fn get_percentage_input() -> f32 {
    loop {
        print!("Enter percentage to convert to TRUE (0-100): ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();

        match input.trim().parse::<f32>() {
            Ok(pct) if (0.0..=100.0).contains(&pct) => return pct,
            _ => println!("❌ Invalid input! Please enter a number between 0 and 100."),
        }
    }
}


#[derive(Clone)]
pub struct TriadicRunResult {
    pub run_number: usize,
    pub fitness_value: f32,
    pub best_degree: Degree,
    pub generations: usize,
    pub final_true_count: usize,
    pub final_limit_count: usize,
    pub final_false_count: usize,
    pub total_clusters: usize,
    pub distance_from_optimum: f32,
}

pub fn run_triadic_peircean_ga() -> Vec<TriadicRunResult> {

    let selected_function = select_benchmark_function();
    let config = FunctionConfig::from_selection(selected_function);

    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║   TRIADIC PEIRCEAN GENETIC ALGORITHM - BENCHMARK OPTIMIZATION   ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    println!("Selected Function: {:?}", config.function_type);
    println!("Configuration:");
    println!("  Population: {} | Runs: {} | Max Generations: {}", POPULATION_SIZE, RUNS, MAX_GENERATIONS);
    println!("  Dimensions: {} | Range: [{}, {}]", config.dimensions, config.x_min, config.x_max);
    println!("  Global Optimum: {}", config.global_optimum);
    println!("  Advanced Features:");
    println!("    ✓ Three Pools (TRUE/LIMIT/FALSE) with internal clustering");
    println!("    ✓ Triadic chromosomes (TU8) with T/F/L degrees");
    println!("    ✓ Triadic fitness (TF32)");
    println!("    ✓ Cross-pool champion breeding");
    println!("    ✓ Degree-based parameter tuning");
    println!("    ✓ Random stumping (33% T, 33% L, 33% F)\n");

    let mut results = Vec::new();
    let mut rng = rand::thread_rng();
    let mut last_ga: Option<TriadicPeirceanGA> = None;

    for run in 0..RUNS {
        println!("\n═══════════════════════════════════════════════════════════════════");
        println!("RUN {}/{}", run + 1, RUNS);
        println!("═══════════════════════════════════════════════════════════════════");

        let mut ga = TriadicPeirceanGA::new(config.clone());
        ga.initialize(&mut rng);

        while !ga.has_converged() {
            ga.evolve(&mut rng);

            if ga.generation % 100 == 0 {
                let (t, l, f, clusters) = ga.get_pool_statistics();
                let total = t + l + f;


                let best_fitness = if !ga.true_pool.individuals.is_empty() {
                    ga.true_pool.individuals
                        .iter()
                        .map(|ind| ind.fitness.get_value())
                        .fold(f32::INFINITY, f32::min)
                } else {
                    ga.best_ever.as_ref()
                        .map(|b| b.fitness.get_value())
                        .unwrap_or(f32::INFINITY)
                };


                let best_display = if best_fitness == 0.0 {
                    format!("0.000000e0 (exact zero)")
                } else if best_fitness < 1e-10 {
                    format!("{:.6e} (very small)", best_fitness)
                } else {
                    format!("{:.6e}", best_fitness)
                };

                println!(
                    "Gen {:4} | Best: {} | TRUE: {:3}% | LIMIT: {:3}% | FALSE: {:3}% | Clusters: {}",
                    ga.generation,
                    best_display,
                    if total > 0 { (t * 100) / total } else { 0 },
                    if total > 0 { (l * 100) / total } else { 0 },
                    if total > 0 { (f * 100) / total } else { 0 },
                    clusters
                );
            }
        }

        let (t, l, f, clusters) = ga.get_pool_statistics();


        let (fitness_value, best_degree, solution) = if !ga.true_pool.individuals.is_empty() {
            let best_from_true = ga.true_pool.individuals
                .iter()
                .min_by(|a, b| {
                    a.fitness.get_value()
                        .partial_cmp(&b.fitness.get_value())
                        .unwrap()
                })
                .unwrap();
            (best_from_true.fitness.get_value(), best_from_true.fitness.get_degree().get_value(), best_from_true.decoded_x.clone())
        } else if let Some(best) = ga.best_ever.as_ref() {
            (best.fitness.get_value(), best.fitness.get_degree().get_value(), best.decoded_x.clone())
        } else {

            let mut dummy_rng = rand::thread_rng();
            let mut dummy = TIndividual::new_random(&mut dummy_rng, ga.generation, &ga.config);
            dummy.evaluate_fitness(&ga.config);
            (dummy.fitness.get_value(), dummy.fitness.get_degree().get_value(), dummy.decoded_x.clone())
        };


        let distance: f32 = solution.iter()
            .map(|x| x.get_value() * x.get_value())
            .sum::<f32>()
            .sqrt();

        println!("\nRun {} Summary:", run + 1);
        println!("  {} Value: {:.10}", config.get_function_name(), fitness_value);
        println!("  Best Degree: {}", match best_degree {
            Degree::T => "TRUE (T)",
            Degree::L => "LIMIT (L)",
            Degree::F => "FALSE (F)",
        });
        println!("  Generations: {}", ga.generation);
        println!("  Distance from Optimum: {:.10}", distance);
        println!("  Final Pools: TRUE={} LIMIT={} FALSE={}", t, l, f);
        println!("  Total Clusters: {}", clusters);

        results.push(TriadicRunResult {
            run_number: run + 1,
            fitness_value,
            best_degree,
            generations: ga.generation,
            final_true_count: t,
            final_limit_count: l,
            final_false_count: f,
            total_clusters: clusters,
            distance_from_optimum: distance,
        });

        last_ga = Some(ga);
    }


    let total_limit_count: usize = results.iter().map(|r| r.final_limit_count).sum();

    if total_limit_count > 0 {
        let mut menu_ga = last_ga.expect("last run GA state");
        let (phase1_best, limit_snapshot) = menu_ga.phase1_snapshot();

        println!("\n╔═══════════════════════════════════════════════════════════════════╗");
        println!(
            "║  LIMIT pool from final run: {} chromosomes (total across runs: {}) ║",
            limit_snapshot.len(),
            total_limit_count
        );
        println!("╚═══════════════════════════════════════════════════════════════════╝\n");
        println!("  Phase-1 TRUE-pool best: {:.6e}\n", phase1_best);

        let choice = show_interactive_menu(&menu_ga);
        let mut rng = rand::thread_rng();

        match choice {
            1 => {
                println!("\n✓ Promoting ALL LIMIT → TRUE (phase-2 cohort only)...");
                let (promoted, to_true, to_false) =
                    build_promoted_from_limit(&limit_snapshot, 100, &config, &mut rng);
                println!(
                    "  Promoted: {} | Discarded: {}",
                    to_true, to_false
                );

                if !promoted.is_empty() {
                    println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                    let phase2_best = menu_ga.run_phase2_promoted(promoted, &mut rng);
                    let final_best = benchmark_common::merge_best(
                        phase1_best as f64,
                        Some(phase2_best as f64),
                    ) as f32;
                    println!(
                        "\n✅ Phase-2 done. Phase-1: {:.6e} | Phase-2: {:.6e} | Final: {:.6e}\n",
                        phase1_best, phase2_best, final_best
                    );
                }
            }
            2 => {
                println!(
                    "\n✓ Discarding all {} LIMIT chromosomes (100% FALSE). Phase-1 best unchanged: {:.6e}\n",
                    limit_snapshot.len(),
                    phase1_best
                );
            }
            3 => {
                let true_pct = get_percentage_input();
                let false_pct = 100.0 - true_pct;

                println!(
                    "\n✓ Promoting {:.0}% LIMIT → TRUE, {:.0}% discarded...",
                    true_pct, false_pct
                );
                let (promoted, to_true, to_false) = build_promoted_from_limit(
                    &limit_snapshot,
                    true_pct.round() as u8,
                    &config,
                    &mut rng,
                );
                println!(
                    "  Promoted: {} | Discarded: {}",
                    to_true, to_false
                );

                if !promoted.is_empty() {
                    println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                    let phase2_best = menu_ga.run_phase2_promoted(promoted, &mut rng);
                    let final_best = benchmark_common::merge_best(
                        phase1_best as f64,
                        Some(phase2_best as f64),
                    ) as f32;
                    println!(
                        "\n✅ Phase-2 done. Phase-1: {:.6e} | Phase-2: {:.6e} | Final: {:.6e}\n",
                        phase1_best, phase2_best, final_best
                    );
                } else {
                    println!("\n  No chromosomes promoted; phase-1 best unchanged.\n");
                }
            }
            4 => {
                println!("\n👋 Exiting without LIMIT post-processing.\n");
            }
            _ => unreachable!(),
        }

        println!("\n✅ LIMIT menu processing complete.\n");
    }

    print_final_statistics(&results);
    results
}

fn print_final_statistics(results: &[TriadicRunResult]) {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║              FINAL RESULTS ({} Runs) - Triadic Peircean GA       ║", RUNS);
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    let fitness_values: Vec<f32> = results.iter().map(|r| r.fitness_value).collect();
    let distances: Vec<f32> = results.iter().map(|r| r.distance_from_optimum).collect();
    let generations: Vec<usize> = results.iter().map(|r| r.generations).collect();

    let best_value = fitness_values.iter().cloned().fold(f32::INFINITY, f32::min);
    let worst_value = fitness_values.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mean_value = fitness_values.iter().sum::<f32>() / fitness_values.len() as f32;

    let min_distance = distances.iter().cloned().fold(f32::INFINITY, f32::min);
    let max_distance = distances.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mean_distance = distances.iter().sum::<f32>() / distances.len() as f32;

    let min_gen = generations.iter().min().copied().unwrap_or(0);
    let max_gen = generations.iter().max().copied().unwrap_or(0);
    let mean_gen = generations.iter().sum::<usize>() as f32 / generations.len() as f32;

    println!("{:<25} {:>15}", "Metric", "Value");
    println!("─────────────────────────────────────────────────────────────");
    println!("{:<25} {:>15.10}", "Best value", best_value);
    println!("{:<25} {:>15.10}", "Worst value", worst_value);
    println!("{:<25} {:>15.10}", "Mean value", mean_value);
    println!("{:<25} {:>15.10}", "Min distance", min_distance);
    println!("{:<25} {:>15.10}", "Max distance", max_distance);
    println!("{:<25} {:>15.10}", "Mean distance", mean_distance);
    println!("{:<25} {:>15}", "Min generations", min_gen);
    println!("{:<25} {:>15}", "Max generations", max_gen);
    println!("{:<25} {:>15.2}", "Mean generations", mean_gen);


    let true_degree_count = results.iter()
        .filter(|r| matches!(r.best_degree, Degree::T))
        .count();
    let limit_degree_count = results.iter()
        .filter(|r| matches!(r.best_degree, Degree::L))
        .count();
    let false_degree_count = results.iter()
        .filter(|r| matches!(r.best_degree, Degree::F))
        .count();

    println!("\n{:<25} {:>15}", "Best Degree Distribution", "Count");
    println!("─────────────────────────────────────────────────────────────");
    println!("{:<25} {:>15}", "TRUE degree", true_degree_count);
    println!("{:<25} {:>15}", "LIMIT degree", limit_degree_count);
    println!("{:<25} {:>15}", "FALSE degree", false_degree_count);
}
