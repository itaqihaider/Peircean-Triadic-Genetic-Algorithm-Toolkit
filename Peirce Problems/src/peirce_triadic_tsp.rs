extern crate triadic_rust;
use triadic_rust::data_types::t_f32::TF32;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::t_enum::Degree;

use rand::Rng;
use rand::seq::SliceRandom;
use std::fmt;

use crate::tsp_problem::TSPProblem;


const POPULATION_SIZE: usize = 50;
const CROSSOVER_RATE: f32 = 0.7;
const BASE_MUTATION_RATE: f32 = 0.2;
const MAX_GENERATIONS: usize = 50;
const STOP_COUNT: usize = 20;
const TOURNAMENT_SIZE: usize = 5;
const NUM_CITIES: usize = 20;
const RUNS: usize = 30;
const BASE_CLUSTER_RADIUS: f32 = 3.0;


const EXCELLENT_FITNESS: f32 = 300.0;
const GOOD_FITNESS: f32 = 600.0;
const POOR_FITNESS: f32 = 2000.0;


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
pub struct TSPIndividual {
    pub route: Vec<usize>,
    pub route_degrees: Vec<Triadic>,
    pub fitness: TF32,
    pub category: PoolCategory,
    pub generation_created: usize,
}

impl TSPIndividual {
    pub fn new_random(rng: &mut impl Rng, num_cities: usize, generation: usize) -> Self {
        let mut route: Vec<usize> = (0..num_cities).collect();
        route.shuffle(rng);

        let route_degrees: Vec<Triadic> = (0..num_cities)
            .map(|_| {
                let rand_val = rng.gen::<f32>();
                let degree = if rand_val < 0.33 {
                    Degree::T
                } else if rand_val < 0.66 {
                    Degree::L
                } else {
                    Degree::F
                };
                Triadic::new(degree)
            })
            .collect();

        TSPIndividual {
            route,
            route_degrees,
            fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
            category: PoolCategory::Limit,
            generation_created: generation,
        }
    }

    pub fn evaluate_fitness(&mut self, problem: &TSPProblem) {
        let distance = problem.calculate_tour_distance(&self.route);
        let degree = if distance < EXCELLENT_FITNESS {
            Degree::T
        } else if distance < GOOD_FITNESS {
            Degree::L
        } else {
            Degree::F
        };
        self.fitness = TF32::new(distance, Triadic::new(degree));
    }

    pub fn classify(&mut self, pop_stats: &PopulationStatistics) {
        let fitness_val = self.fitness.get_value();
        let fitness_degree = self.fitness.get_degree().get_value();

        if fitness_val < EXCELLENT_FITNESS {
            self.category = PoolCategory::True;
            return;
        }

        let fitness_range = pop_stats.worst_fitness - pop_stats.best_fitness;
        const MIN_FITNESS_RANGE: f32 = 1e-6;

        if fitness_range > MIN_FITNESS_RANGE {
            let fitness_percentile = (fitness_val - pop_stats.best_fitness) / fitness_range;

            if fitness_percentile < 0.3 {
                match fitness_degree {
                    Degree::F => self.category = PoolCategory::Limit,
                    Degree::L | Degree::T => self.category = PoolCategory::True,
                }
            } else if fitness_percentile < 0.7 {
                match fitness_degree {
                    Degree::F => self.category = PoolCategory::False,
                    Degree::L | Degree::T => self.category = PoolCategory::Limit,
                }
            } else {
                match fitness_degree {
                    Degree::F | Degree::L => self.category = PoolCategory::False,
                    Degree::T => self.category = PoolCategory::Limit,
                }
            }
        } else {
            match fitness_degree {
                Degree::F => self.category = PoolCategory::False,
                Degree::L => self.category = PoolCategory::Limit,
                Degree::T => self.category = PoolCategory::True,
            }
        }

        if fitness_val > POOR_FITNESS {
            self.category = PoolCategory::False;
        }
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
    pub fn calculate(population: &[TSPIndividual]) -> Self {
        let mut stats = PopulationStatistics {
            mean: 0.0,
            std_dev: 0.0,
            best_fitness: f32::INFINITY,
            worst_fitness: f32::NEG_INFINITY,
            count_true: 0,
            count_limit: 0,
            count_false: 0,
        };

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


#[derive(Clone)]
pub struct TSPCluster {
    pub center_route: Vec<usize>,
    pub members: Vec<TSPIndividual>,
    pub average_fitness: f32,
    pub dominant_degree: Degree,
}

impl TSPCluster {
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

fn route_distance(route1: &[usize], route2: &[usize]) -> f32 {

    let mut diff = 0;
    for i in 0..route1.len().min(route2.len()) {
        if route1[i] != route2[i] {
            diff += 1;
        }
    }
    diff as f32
}

pub struct PoolWithClusters {
    pub individuals: Vec<TSPIndividual>,
    pub clusters: Vec<TSPCluster>,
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
                let distance = route_distance(&center.route, &individual.route);
                if distance <= self.cluster_radius {
                    cluster_members.push(individual.clone());
                    to_remove.push(i);
                }
            }

            for &i in to_remove.iter().rev() {
                remaining.remove(i);
            }

            let mut cluster = TSPCluster {
                center_route: center.route.clone(),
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


fn order_crossover(
    parent1: &TSPIndividual,
    parent2: &TSPIndividual,
    rng: &mut impl Rng,
    generation: usize,
) -> (TSPIndividual, TSPIndividual) {
    let n = parent1.route.len();
    let start = rng.gen_range(0..n);
    let end = rng.gen_range(start..=n);

    let mut child1_route = vec![usize::MAX; n];
    let mut child1_degrees = vec![Triadic::new(Degree::L); n];

    for i in start..end {
        child1_route[i] = parent1.route[i];
        child1_degrees[i] = parent1.route_degrees[i].copy();
    }

    let mut idx = end % n;
    for &city in &parent2.route {
        if !child1_route.contains(&city) {
            while child1_route[idx] != usize::MAX {
                idx = (idx + 1) % n;
            }
            child1_route[idx] = city;
            child1_degrees[idx] = parent2.route_degrees[parent2.route.iter().position(|&x| x == city).unwrap()].copy();
            idx = (idx + 1) % n;
        }
    }

    let mut child2_route = vec![usize::MAX; n];
    let mut child2_degrees = vec![Triadic::new(Degree::L); n];

    for i in start..end {
        child2_route[i] = parent2.route[i];
        child2_degrees[i] = parent2.route_degrees[i].copy();
    }

    let mut idx = end % n;
    for &city in &parent1.route {
        if !child2_route.contains(&city) {
            while child2_route[idx] != usize::MAX {
                idx = (idx + 1) % n;
            }
            child2_route[idx] = city;
            child2_degrees[idx] = parent1.route_degrees[parent1.route.iter().position(|&x| x == city).unwrap()].copy();
            idx = (idx + 1) % n;
        }
    }

    (
        TSPIndividual {
            route: child1_route,
            route_degrees: child1_degrees,
            fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
            category: PoolCategory::Limit,
            generation_created: generation,
        },
        TSPIndividual {
            route: child2_route,
            route_degrees: child2_degrees,
            fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
            category: PoolCategory::Limit,
            generation_created: generation,
        },
    )
}

fn swap_mutation(individual: &mut TSPIndividual, mutation_rate: f32, rng: &mut impl Rng) {
    if rng.gen::<f32>() < mutation_rate {
        let i = rng.gen_range(0..individual.route.len());
        let j = rng.gen_range(0..individual.route.len());
        individual.route.swap(i, j);
        individual.route_degrees.swap(i, j);
    }
}


pub struct PeirceTriadicTSP {
    pub true_pool: PoolWithClusters,
    pub limit_pool: PoolWithClusters,
    pub false_pool: PoolWithClusters,
    pub generation: usize,
    pub best_ever: Option<TSPIndividual>,
    pub stagnation_count: usize,
    pub problem: TSPProblem,
    pub fitness_history: Vec<f32>,
    pub stagnation_points: Vec<usize>,
}

impl PeirceTriadicTSP {
    pub fn new(problem: TSPProblem) -> Self {
        PeirceTriadicTSP {
            true_pool: PoolWithClusters::new(PoolCategory::True),
            limit_pool: PoolWithClusters::new(PoolCategory::Limit),
            false_pool: PoolWithClusters::new(PoolCategory::False),
            generation: 0,
            best_ever: None,
            stagnation_count: 0,
            problem,
            fitness_history: Vec::new(),
            stagnation_points: Vec::new(),
        }
    }

    pub fn initialize(&mut self, rng: &mut impl Rng) {
        let mut population: Vec<TSPIndividual> = (0..POPULATION_SIZE)
            .map(|_| TSPIndividual::new_random(rng, self.problem.num_cities, 0))
            .collect();

        for ind in &mut population {
            ind.evaluate_fitness(&self.problem);
        }

        for mut ind in population {
            ind.category = PoolCategory::Limit;
            self.limit_pool.individuals.push(ind);
        }

        self.best_ever = None;
    }

    fn assign_to_pool(&mut self, individual: TSPIndividual) {
        match individual.category {
            PoolCategory::True => self.true_pool.individuals.push(individual),
            PoolCategory::Limit => self.limit_pool.individuals.push(individual),
            PoolCategory::False => self.false_pool.individuals.push(individual),
        }
    }

    pub fn update_best(&mut self) {

        let mut combined: Vec<&TSPIndividual> = Vec::new();
        combined.extend(self.true_pool.individuals.iter());
        combined.extend(self.limit_pool.individuals.iter());
        combined.extend(self.false_pool.individuals.iter());

        if let Some(best_individual) = combined
            .into_iter()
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
                if self.stagnation_count == 1 {
                    self.stagnation_points.push(self.generation);
                }
            }
        } else {
            self.stagnation_count += 1;
        }

        let current_best = self.best_ever.as_ref()
            .map(|b| b.fitness.get_value())
            .unwrap_or(f32::INFINITY);
        self.fitness_history.push(current_best);
    }

    fn cluster_all_pools(&mut self) {
        self.true_pool.perform_clustering();
        self.limit_pool.perform_clustering();
        self.false_pool.perform_clustering();
    }

    fn evolve_cluster(
        &self,
        cluster: &TSPCluster,
        pool_category: &PoolCategory,
        rng: &mut impl Rng,
    ) -> (Vec<TSPIndividual>, TSPIndividual) {
        let mut offspring = Vec::new();
        let mutation_rate = match pool_category {
            PoolCategory::True => 0.02,
            PoolCategory::Limit => 0.1,
            PoolCategory::False => 0.98,
        };

        for _ in 0..cluster.members.len() {
            let parent1 = cluster.members.choose(rng).unwrap();
            let parent2 = cluster.members.choose(rng).unwrap();

            let (mut child1, _) = if rng.gen::<f32>() < CROSSOVER_RATE {
                order_crossover(parent1, parent2, rng, self.generation)
            } else {
                (parent1.clone(), parent2.clone())
            };

            swap_mutation(&mut child1, mutation_rate, rng);
            child1.evaluate_fitness(&self.problem);
            offspring.push(child1);
        }

        let champion = cluster.members.iter()
            .min_by(|a, b| {
                a.fitness.get_value()
                    .partial_cmp(&b.fitness.get_value())
                    .unwrap()
            })
            .unwrap()
            .clone();

        (offspring, champion)
    }

    fn cross_pool_evolution(
        &self,
        champions: &[(TSPIndividual, PoolCategory)],
        rng: &mut impl Rng,
    ) -> Vec<TSPIndividual> {
        let mut evolved = Vec::new();

        for _ in 0..champions.len().min(10) {
            let parent1 = champions.choose(rng).unwrap();
            let parent2 = champions.choose(rng).unwrap();

            let (mut child, _) = if rng.gen::<f32>() < CROSSOVER_RATE {
                order_crossover(&parent1.0, &parent2.0, rng, self.generation)
            } else {
                (parent1.0.clone(), parent2.0.clone())
            };

            swap_mutation(&mut child, BASE_MUTATION_RATE, rng);
            child.evaluate_fitness(&self.problem);
            evolved.push(child);
        }

        evolved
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
            new_randoms.push(TSPIndividual::new_random(rng, self.problem.num_cities, self.generation));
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
    }

    pub fn true_pool_best_fitness(&self) -> f32 {
        self.true_pool
            .individuals
            .iter()
            .map(|ind| ind.fitness.get_value())
            .fold(f32::INFINITY, f32::min)
    }

    pub fn phase1_snapshot(&self) -> (f32, Vec<TSPIndividual>) {
        (
            self.true_pool_best_fitness(),
            self.limit_pool.individuals.clone(),
        )
    }

    pub fn run_phase2_promoted(
        &mut self,
        promoted: Vec<TSPIndividual>,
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
            cohort.push(TSPIndividual::new_random(
                rng,
                self.problem.num_cities,
                self.generation,
            ));
        }

        for _ in 0..p2_gens {
            self.true_pool.individuals.clear();
            self.limit_pool.individuals.clear();
            self.false_pool.individuals.clear();

            for mut ind in cohort.drain(..) {
                ind.category = PoolCategory::True;
                for d in ind.route_degrees.iter_mut() {
                    *d = Triadic::new(Degree::T);
                }
                ind.evaluate_fitness(&self.problem);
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

    pub fn has_converged(&self) -> bool {

        if self.generation >= MAX_GENERATIONS {
            return true;
        }

        if let Some(ref best) = self.best_ever {
            if best.fitness.get_value() < EXCELLENT_FITNESS {
                return true;
            }
        }

        if self.generation > 50 && self.stagnation_count >= STOP_COUNT {
            if let Some(ref best) = self.best_ever {
                return best.fitness.get_value() < GOOD_FITNESS;
            }
        }

        false
    }
}
