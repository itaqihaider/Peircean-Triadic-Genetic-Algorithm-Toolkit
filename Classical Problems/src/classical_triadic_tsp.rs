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
const MUTATION_RATE: f32 = 0.02;
const MAX_GENERATIONS: usize = 50;
const STOP_COUNT: usize = 20;
const TOURNAMENT_SIZE: usize = 5;
const NUM_CITIES: usize = 20;
const RUNS: usize = 30;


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


fn swap_mutation(individual: &mut TSPIndividual, rng: &mut impl Rng) {
    if rng.gen::<f32>() < MUTATION_RATE {
        let i = rng.gen_range(0..individual.route.len());
        let j = rng.gen_range(0..individual.route.len());
        individual.route.swap(i, j);
        individual.route_degrees.swap(i, j);
    }
}


fn tournament_selection(pool: &[TSPIndividual], rng: &mut impl Rng) -> Option<TSPIndividual> {
    if pool.is_empty() {
        return None;
    }

    let mut best: Option<&TSPIndividual> = None;
    for _ in 0..TOURNAMENT_SIZE.min(pool.len()) {
        let idx = rng.gen_range(0..pool.len());
        let candidate = &pool[idx];
        best = match best {
            None => Some(candidate),
            Some(current) => {
                if candidate.fitness.get_value() < current.fitness.get_value() {
                    Some(candidate)
                } else {
                    Some(current)
                }
            }
        };
    }
    best.map(|b| (*b).clone())
}


pub struct ClassicalTriadicTSP {
    pub true_pool: Vec<TSPIndividual>,
    pub limit_pool: Vec<TSPIndividual>,
    pub false_pool: Vec<TSPIndividual>,
    pub generation: usize,
    pub best_ever: Option<TSPIndividual>,
    pub generations_without_improvement: usize,
    pub problem: TSPProblem,

    pub fitness_history: Vec<f32>,
    pub stagnation_points: Vec<usize>,
}

impl ClassicalTriadicTSP {
    pub fn new(problem: TSPProblem) -> Self {
        ClassicalTriadicTSP {
            true_pool: Vec::new(),
            limit_pool: Vec::new(),
            false_pool: Vec::new(),
            generation: 0,
            best_ever: None,
            generations_without_improvement: 0,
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
            self.limit_pool.push(ind);
        }

        self.best_ever = None;
    }

    fn assign_to_pool(&mut self, individual: TSPIndividual) {
        match individual.category {
            PoolCategory::True => self.true_pool.push(individual),
            PoolCategory::Limit => self.limit_pool.push(individual),
            PoolCategory::False => self.false_pool.push(individual),
        }
    }

    pub fn update_best(&mut self) {

        let mut combined: Vec<&TSPIndividual> = Vec::new();
        combined.extend(self.true_pool.iter());
        combined.extend(self.limit_pool.iter());
        combined.extend(self.false_pool.iter());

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
                self.generations_without_improvement = 0;
            } else {
                self.generations_without_improvement += 1;

                if self.generations_without_improvement == 1 {
                    self.stagnation_points.push(self.generation);
                }
            }
        } else {
            self.generations_without_improvement += 1;
        }


        let current_best = self.best_ever.as_ref()
            .map(|b| b.fitness.get_value())
            .unwrap_or(f32::INFINITY);
        self.fitness_history.push(current_best);
    }

    fn select_parent(&self, rng: &mut impl Rng) -> TSPIndividual {

        if let Some(parent) = tournament_selection(&self.true_pool, rng) {
            return parent;
        }
        if let Some(parent) = tournament_selection(&self.limit_pool, rng) {
            return parent;
        }
        tournament_selection(&self.false_pool, rng)
            .unwrap_or_else(|| TSPIndividual::new_random(rng, self.problem.num_cities, self.generation))
    }

    pub fn evolve(&mut self, rng: &mut impl Rng) {
        self.generation += 1;

        let mut new_population = Vec::new();

        while new_population.len() < POPULATION_SIZE {
            let parent1 = self.select_parent(rng);
            let parent2 = self.select_parent(rng);

            let (mut child1, mut child2) = if rng.gen::<f32>() < CROSSOVER_RATE {
                order_crossover(&parent1, &parent2, rng, self.generation)
            } else {
                (parent1.clone(), parent2.clone())
            };

            swap_mutation(&mut child1, rng);
            swap_mutation(&mut child2, rng);

            child1.evaluate_fitness(&self.problem);
            child2.evaluate_fitness(&self.problem);

            new_population.push(child1);
            if new_population.len() < POPULATION_SIZE {
                new_population.push(child2);
            }
        }


        let num_elite = (POPULATION_SIZE as f32 * 0.05) as usize;
        let mut elite: Vec<TSPIndividual> = self.true_pool
            .iter()
            .chain(self.limit_pool.iter())
            .chain(self.false_pool.iter())
            .cloned()
            .collect();

        elite.sort_by(|a, b| {
            a.fitness.get_value()
                .partial_cmp(&b.fitness.get_value())
                .unwrap()
        });
        elite.truncate(num_elite);

        new_population.truncate(POPULATION_SIZE - elite.len());
        new_population.extend(elite);


        let pop_stats = PopulationStatistics::calculate(&new_population);
        for mut ind in new_population {
            ind.classify(&pop_stats);
            self.assign_to_pool(ind);
        }

        self.update_best();
    }


    pub fn true_pool_best_fitness(&self) -> f32 {
        self.true_pool
            .iter()
            .map(|ind| ind.fitness.get_value())
            .fold(f32::INFINITY, f32::min)
    }


    pub fn phase1_snapshot(&self) -> (f32, Vec<TSPIndividual>) {
        (
            self.true_pool_best_fitness(),
            self.limit_pool.clone(),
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
            self.true_pool.clear();
            self.limit_pool.clear();
            self.false_pool.clear();

            for mut ind in cohort.drain(..) {
                ind.category = PoolCategory::True;
                for d in ind.route_degrees.iter_mut() {
                    *d = Triadic::new(Degree::T);
                }
                ind.evaluate_fitness(&self.problem);
                self.true_pool.push(ind);
            }

            if self.true_pool.is_empty() {
                break;
            }

            self.evolve(rng);

            let pool_best = self.true_pool_best_fitness();
            if pool_best < best {
                best = pool_best;
            }

            cohort = self
                .true_pool
                .drain(..)
                .chain(self.limit_pool.drain(..))
                .chain(self.false_pool.drain(..))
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

        if self.generation > 50 && self.generations_without_improvement >= STOP_COUNT {
            if let Some(ref best) = self.best_ever {
                return best.fitness.get_value() < GOOD_FITNESS;
            }
        }

        false
    }
}
