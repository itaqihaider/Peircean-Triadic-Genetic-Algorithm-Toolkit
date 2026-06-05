extern crate triadic_rust;
use triadic_rust::data_types::t_f32::TF32;
use triadic_rust::data_types::t_u8::TU8;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::operators::triadic_op::{TriadicArithmeticOp, TriadicRelationalOp, TriadicLogicalOp};
use triadic_rust::t_enum::Degree;

use rand::Rng;
use rand::seq::SliceRandom;
use std::fmt;
use std::io::{self, Write};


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


const EXCELLENT_FITNESS: f32 = 1e-8;
const GOOD_FITNESS: f32 = 1.0;
const POOR_FITNESS: f32 = 100.0;


const SIGMA_MULTIPLIER_TRUE: f32 = 2.0;
const SIGMA_MULTIPLIER_LIMIT: f32 = 3.0;


const X_BOUNDARY_TOLERANCE: f32 = 0.01;


const MIN_TRUE_PERCENTAGE: f32 = 0.05;
const MAX_FALSE_PERCENTAGE: f32 = 0.4;


#[derive(Clone, Debug)]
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

    pub fn new_random(rng: &mut impl Rng, generation: usize) -> Self {
        let chromosome: Vec<TU8> = (0..CHROMOSOME_LENGTH)
            .map(|_| {
                let bit = if rng.random::<f32>() < 0.5 { 0 } else { 1 };


                let degree = match rng.random::<f32>() {
                    x if x < 0.33 => Degree::T,
                    x if x < 0.66 => Degree::L,
                    _ => Degree::F,
                };

                TU8::new(bit, Triadic::new(degree))
            })
            .collect();

        TIndividual {
            chromosome,
            fitness: TF32::default(),
            decoded_x: vec![TF32::default(); DIMENSION],
            category: PoolCategory::Limit,
            generation_created: generation,
        }
    }


    pub fn decode(&mut self) {
        self.decoded_x = decode_chromosome_triadic(&self.chromosome);
    }


    pub fn evaluate_fitness(&mut self) {

        self.decode();
        self.fitness = fitness_function_f1_triadic(&self.decoded_x);
    }


    pub fn classify(&mut self, pop_stats: &PopulationStatistics) {
        let fitness_val = self.fitness.get_value();
        let fitness_degree = self.fitness.get_degree().get_value();


        if fitness_val < EXCELLENT_FITNESS {
            self.category = PoolCategory::True;
            return;
        }


        if fitness_val < GOOD_FITNESS {

            self.category = PoolCategory::True;
            return;
        }


        let fitness_range = pop_stats.worst_fitness - pop_stats.best_fitness;

        const MIN_FITNESS_RANGE: f32 = 1e-15;

        if fitness_range > MIN_FITNESS_RANGE {
            let fitness_percentile = (fitness_val - pop_stats.best_fitness) / fitness_range;

            if fitness_percentile < 0.3 {

                match fitness_degree {
                    Degree::F => {

                        self.category = PoolCategory::Limit;
                        return;
                    }
                    Degree::L | Degree::T => {

                        self.category = PoolCategory::True;
                        return;
                    }
                }
            } else if fitness_percentile < 0.7 {

                match fitness_degree {
                    Degree::F => {
                        self.category = PoolCategory::False;
                        return;
                    }
                    Degree::L | Degree::T => {
                        self.category = PoolCategory::Limit;
                        return;
                    }
                }
            } else {

                match fitness_degree {
                    Degree::F => {
                        self.category = PoolCategory::False;
                        return;
                    }
                    Degree::L => {
                        self.category = PoolCategory::False;
                        return;
                    }
                    Degree::T => {

                        self.category = PoolCategory::Limit;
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

                    let x_val = x.get_value();
                    if x_val < X_MIN - X_BOUNDARY_TOLERANCE || x_val > X_MAX + X_BOUNDARY_TOLERANCE {
                        if matches!(self.category, PoolCategory::True) {
                            self.category = PoolCategory::Limit;
                        } else if matches!(self.category, PoolCategory::Limit) {
                            self.category = PoolCategory::False;
                        }
                    }
                }
            }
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

pub struct TriadicGA {
    pub true_pool: Vec<TIndividual>,
    pub limit_pool: Vec<TIndividual>,
    pub false_pool: Vec<TIndividual>,
    pub generation: usize,
    pub best_ever: Option<TIndividual>,
    pub generations_without_improvement: usize,
}

impl TriadicGA {
    pub fn new() -> Self {
        TriadicGA {
            true_pool: Vec::new(),
            limit_pool: Vec::new(),
            false_pool: Vec::new(),
            generation: 0,
            best_ever: None,
            generations_without_improvement: 0,
        }
    }


    pub fn initialize(&mut self, rng: &mut impl Rng) {
        let mut population: Vec<TIndividual> = (0..POPULATION_SIZE)
            .map(|_| TIndividual::new_random(rng, 0))
            .collect();


        self.evaluate_population(&mut population);


        for mut ind in population {
            ind.category = PoolCategory::Limit;
            self.limit_pool.push(ind);
        }


        self.best_ever = None;
    }


    fn evaluate_population(&self, population: &mut Vec<TIndividual>) {
        for ind in population.iter_mut() {
            ind.evaluate_fitness();
        }
    }


    fn assign_to_pool(&mut self, individual: TIndividual) {
        match individual.category {
            PoolCategory::True => self.true_pool.push(individual),
            PoolCategory::Limit => self.limit_pool.push(individual),
            PoolCategory::False => self.false_pool.push(individual),
        }
    }


    pub fn update_best(&mut self) {

        if let Some(best_individual) = self.true_pool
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
                self.generations_without_improvement = 0;
            } else {
                self.generations_without_improvement += 1;
            }
        } else {

            self.generations_without_improvement += 1;
        }
    }


    pub fn true_pool_best_fitness(&self) -> f32 {
        self.true_pool
            .iter()
            .map(|ind| ind.fitness.get_value())
            .fold(f32::INFINITY, f32::min)
    }


    pub fn phase1_snapshot(&self) -> (f32, Vec<TIndividual>) {
        (
            self.true_pool_best_fitness(),
            self.limit_pool.clone(),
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
            cohort.push(TIndividual::new_random(rng, self.generation));
        }

        for _ in 0..p2_gens {
            self.true_pool.clear();
            self.limit_pool.clear();
            self.false_pool.clear();

            for mut ind in cohort.drain(..) {
                ind.category = PoolCategory::True;
                for bit in ind.chromosome.iter_mut() {
                    bit.set_degree(Triadic::new(Degree::T));
                }
                ind.evaluate_fitness();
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


    fn tournament_selection(pool: &[TIndividual], rng: &mut impl Rng) -> Option<TIndividual> {
        if pool.is_empty() {
            return None;
        }

        let mut best: Option<&TIndividual> = None;

        for _ in 0..TOURNAMENT_SIZE.min(pool.len()) {
            let idx = rng.random_range(0..pool.len());
            let candidate = &pool[idx];

            best = match best {
                None => Some(candidate),
                Some(current_best) => {

                    let comp_result = candidate.fitness.tlt(current_best.fitness);
                    match comp_result.get_degree().get_value() {
                        Degree::T => Some(candidate),
                        Degree::L => {

                            if rng.random::<f32>() < 0.5 {
                                Some(candidate)
                            } else {
                                Some(current_best)
                            }
                        }
                        Degree::F => Some(current_best),
                    }
                }
            };
        }

        best.cloned()
    }


    pub fn evolve(&mut self, rng: &mut impl Rng) {
        self.generation += 1;

        let mut new_population = Vec::new();


        while new_population.len() < POPULATION_SIZE {

            let parent1 = self.select_parent(rng);
            let parent2 = self.select_parent(rng);


            let (mut child1, mut child2) = if rng.random::<f32>() < CROSSOVER_RATE {
                crossover_triadic(&parent1, &parent2, rng, self.generation)
            } else {
                (parent1.clone(), parent2.clone())
            };


            mutate_triadic(&mut child1, rng);
            mutate_triadic(&mut child2, rng);


            child1.evaluate_fitness();
            child2.evaluate_fitness();

            new_population.push(child1);
            if new_population.len() < POPULATION_SIZE {
                new_population.push(child2);
            }
        }


        let num_elite = (POPULATION_SIZE as f32 * 0.05) as usize;
        let mut elite: Vec<TIndividual> = self.true_pool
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


        let mut temp_population = new_population.clone();
        let pop_stats = PopulationStatistics::calculate(&temp_population);


        self.true_pool.clear();
        self.limit_pool.clear();
        self.false_pool.clear();


        for mut ind in new_population {
            ind.classify(&pop_stats);
            self.assign_to_pool(ind);
        }


        self.update_best();


        self.check_population_health();
    }


    fn select_parent(&self, rng: &mut impl Rng) -> TIndividual {

        let r = rng.random::<f32>();

        if r < 0.6 && !self.true_pool.is_empty() {

            Self::tournament_selection(&self.true_pool, rng)
                .unwrap_or_else(|| self.select_fallback(rng))
        } else if r < 0.95 && !self.limit_pool.is_empty() {

            Self::tournament_selection(&self.limit_pool, rng)
                .unwrap_or_else(|| self.select_fallback(rng))
        } else if !self.false_pool.is_empty() {

            Self::tournament_selection(&self.false_pool, rng)
                .unwrap_or_else(|| self.select_fallback(rng))
        } else {
            self.select_fallback(rng)
        }
    }


    fn select_fallback(&self, rng: &mut impl Rng) -> TIndividual {
        if !self.limit_pool.is_empty() {
            Self::tournament_selection(&self.limit_pool, rng).unwrap()
        } else if !self.true_pool.is_empty() {
            Self::tournament_selection(&self.true_pool, rng).unwrap()
        } else if !self.false_pool.is_empty() {
            Self::tournament_selection(&self.false_pool, rng).unwrap()
        } else {

            let mut ind = TIndividual::new_random(rng, self.generation);
            ind.evaluate_fitness();
            ind
        }
    }


    fn check_population_health(&mut self) {
        let total = self.true_pool.len() + self.limit_pool.len() + self.false_pool.len();


        if total == 0 {

            let mut rng = rand::rng();
            for _ in 0..POPULATION_SIZE {
                let mut new_ind = TIndividual::new_random(&mut rng, self.generation);
                new_ind.evaluate_fitness();
                new_ind.category = PoolCategory::Limit;
                self.limit_pool.push(new_ind);
            }
            return;
        }

        let false_percentage = self.false_pool.len() as f32 / total as f32;

        if false_percentage > MAX_FALSE_PERCENTAGE {


            let to_replace = self.false_pool.len() / 2;
            self.false_pool.truncate(self.false_pool.len() - to_replace);

            let mut rng = rand::rng();
            for _ in 0..to_replace {
                let mut new_ind = TIndividual::new_random(&mut rng, self.generation);
                new_ind.evaluate_fitness();
                new_ind.category = PoolCategory::Limit;
                self.limit_pool.push(new_ind);
            }
        }


    }


    pub fn has_converged(&self) -> bool {


        if let Some(ref best) = self.best_ever {
            if best.fitness.get_value() < 1e-10 {
                return true;
            }
        }


        if self.generation > 1000 && self.generations_without_improvement >= STOP_COUNT {

            if let Some(ref best) = self.best_ever {
                return best.fitness.get_value() < 1e-5;
            }
        }

        false
    }


    pub fn get_statistics(&self) -> PopulationStatistics {
        let all_individuals: Vec<TIndividual> = self.true_pool.iter()
            .chain(self.limit_pool.iter())
            .chain(self.false_pool.iter())
            .cloned()
            .collect();

        let mut stats = PopulationStatistics::calculate(&all_individuals);


        if !self.true_pool.is_empty() {
            let true_fitness: Vec<f32> = self.true_pool
                .iter()
                .map(|ind| ind.fitness.get_value())
                .collect();
            stats.best_fitness = true_fitness.iter().cloned().fold(f32::INFINITY, f32::min);
        } else {

            stats.best_fitness = all_individuals
                .iter()
                .map(|ind| ind.fitness.get_value())
                .fold(f32::INFINITY, f32::min);
        }

        stats
    }
}


fn decode_chromosome_triadic(chromosome: &[TU8]) -> Vec<TF32> {
    let mut x_values = Vec::with_capacity(DIMENSION);

    for dim in 0..DIMENSION {
        let start = dim * BITS_PER_DIMENSION;
        let end = start + BITS_PER_DIMENSION;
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


        let max_int = (1u64 << BITS_PER_DIMENSION) - 1;
        let normalized = int_value_u32 as f32 / max_int as f32;


        let scaled_value = X_MIN + normalized * (X_MAX - X_MIN);

        x_values.push(TF32::new(scaled_value, Triadic::new(result_degree)));
    }

    x_values
}


fn fitness_function_f1_triadic(x: &[TF32]) -> TF32 {

    let mut sum = TF32::new(0.0, Triadic::new(Degree::T));

    for (i, x_i) in x.iter().enumerate() {

        let coefficient_val = 10.0_f32.powi(i as i32);
        let coefficient = TF32::new(coefficient_val, Triadic::new(Degree::T));


        let x_squared = x_i.tmul(*x_i);


        let term = coefficient.tmul(x_squared);


        sum = sum.tplus(term);
    }

    sum
}


fn crossover_triadic(
    parent1: &TIndividual,
    parent2: &TIndividual,
    rng: &mut impl Rng,
    generation: usize,
) -> (TIndividual, TIndividual) {
    let len = parent1.chromosome.len();


    let mut points: Vec<usize> = (1..len).collect();
    points.shuffle(rng);
    points.truncate(NUM_CROSSOVER_POINTS);
    points.sort();

    let mut child1_chrom = Vec::new();
    let mut child2_chrom = Vec::new();

    let mut swap = false;
    let mut last_point = 0;

    for &point in &points {
        for i in last_point..point {
            if swap {

                let p1_bit = &parent1.chromosome[i];
                let p2_bit = &parent2.chromosome[i];


                let child1_value = p2_bit.get_value();
                let child2_value = p1_bit.get_value();


                let child1_degree = p1_bit.tand(*p2_bit);
                let child2_degree = p2_bit.tand(*p1_bit);

                child1_chrom.push(TU8::new(child1_value, child1_degree));
                child2_chrom.push(TU8::new(child2_value, child2_degree));
            } else {

                let p1_bit = &parent1.chromosome[i];
                let p2_bit = &parent2.chromosome[i];

                let child1_value = p1_bit.get_value();
                let child2_value = p2_bit.get_value();


                let child1_degree = p1_bit.tand(*p2_bit);
                let child2_degree = p2_bit.tand(*p1_bit);

                child1_chrom.push(TU8::new(child1_value, child1_degree));
                child2_chrom.push(TU8::new(child2_value, child2_degree));
            }
        }
        swap = !swap;
        last_point = point;
    }


    for i in last_point..len {
        if swap {
            let p1_bit = &parent1.chromosome[i];
            let p2_bit = &parent2.chromosome[i];

            let child1_value = p2_bit.get_value();
            let child2_value = p1_bit.get_value();

            let child1_degree = p1_bit.tand(*p2_bit);
            let child2_degree = p2_bit.tand(*p1_bit);

            child1_chrom.push(TU8::new(child1_value, child1_degree));
            child2_chrom.push(TU8::new(child2_value, child2_degree));
        } else {
            let p1_bit = &parent1.chromosome[i];
            let p2_bit = &parent2.chromosome[i];

            let child1_value = p1_bit.get_value();
            let child2_value = p2_bit.get_value();

            let child1_degree = p1_bit.tand(*p2_bit);
            let child2_degree = p2_bit.tand(*p1_bit);

            child1_chrom.push(TU8::new(child1_value, child1_degree));
            child2_chrom.push(TU8::new(child2_value, child2_degree));
        }
    }

    let child1 = TIndividual {
        chromosome: child1_chrom,
        fitness: TF32::default(),
        decoded_x: Vec::new(),
        category: PoolCategory::Limit,
        generation_created: generation,
    };

    let child2 = TIndividual {
        chromosome: child2_chrom,
        fitness: TF32::default(),
        decoded_x: Vec::new(),
        category: PoolCategory::Limit,
        generation_created: generation,
    };

    (child1, child2)
}


fn mutate_triadic(individual: &mut TIndividual, rng: &mut impl Rng) {
    for bit in individual.chromosome.iter_mut() {
        let current_degree = bit.get_degree().get_value();
        let current_value = bit.get_value();

        match current_degree {
            Degree::T => {

                if rng.random::<f32>() < MUTATION_RATE {
                    let new_value = 1 - current_value;
                    bit.set_value(new_value);
                }
            }
            Degree::L => {


            }
            Degree::F => {


                if rng.random::<f32>() < (1.0 - MUTATION_RATE) {


                    let new_value = 1 - current_value;
                    bit.set_value(new_value);
                }
            }
        }
    }
}


pub struct RunResult {
    pub run_number: usize,
    pub best_fitness: f32,
    pub best_category: String,
    pub generations: usize,
    pub final_true_count: usize,
    pub final_limit_count: usize,
    pub final_false_count: usize,
    pub converged: bool,
}


fn build_promoted_from_limit(
    limit: &[TIndividual],
    true_percent: u8,
    rng: &mut impl Rng,
) -> (Vec<TIndividual>, usize, usize) {
    let n = limit.len();
    if n == 0 {
        return (Vec::new(), 0, 0);
    }
    let true_count = ((n as f32) * (true_percent as f32 / 100.0)).round() as usize;
    let true_count = true_count.min(n);
    let false_count = n - true_count;

    let mut indices: Vec<usize> = (0..n).collect();
    indices.shuffle(rng);
    let set: std::collections::HashSet<usize> = indices[..true_count].iter().copied().collect();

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
                p.evaluate_fitness();
                Some(p)
            } else {
                None
            }
        })
        .collect();
    (promoted, true_count, false_count)
}


fn show_interactive_menu(ga: &TriadicGA) -> i32 {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║           LIMIT CHROMOSOME MANAGEMENT MENU                       ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    println!("Current Population Status:");
    println!("  ✓ TRUE Pool:  {} chromosomes (high-quality solutions)", ga.true_pool.len());
    println!("  ⧗ LIMIT Pool: {} chromosomes (uncertain solutions)", ga.limit_pool.len());
    println!("  ✗ FALSE Pool: {} chromosomes (poor solutions)\n", ga.false_pool.len());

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

pub fn run_triadic_ga() -> Vec<RunResult> {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║   TRIADIC GENETIC ALGORITHM - F1 OPTIMIZATION                    ║");
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");

    println!("Configuration:");
    println!("  Population: {} | Runs: {} | Max Generations: {}", POPULATION_SIZE, RUNS, MAX_GENERATIONS);
    println!("  Dimensions: {} | Range: [{}, {}]", DIMENSION, X_MIN, X_MAX);
    println!("\nClassification Thresholds:");
    println!("  Excellent Fitness (TRUE): < {:.2e}", EXCELLENT_FITNESS);
    println!("  Good Fitness (TRUE): < {:.2}", GOOD_FITNESS);
    println!("  Poor Fitness (FALSE): > {:.2}", POOR_FITNESS);
    println!("  Statistical: {}σ (TRUE), {}σ (LIMIT)\n", SIGMA_MULTIPLIER_TRUE, SIGMA_MULTIPLIER_LIMIT);

    let mut results = Vec::new();
    let mut last_ga: Option<TriadicGA> = None;

    for run in 0..RUNS {
        println!("═══════════════════════════════════════════════════════════════════");
        println!("RUN {}/{}", run + 1, RUNS);
        println!("═══════════════════════════════════════════════════════════════════");

        let mut rng = rand::rng();
        let mut ga = TriadicGA::new();
        ga.initialize(&mut rng);


        while ga.generation < MAX_GENERATIONS {
            ga.evolve(&mut rng);


            if ga.generation % 100 == 0 {
                let stats = ga.get_statistics();

                let best_display = if stats.best_fitness == 0.0 {
                    format!("0.000000e0 (exact zero)")
                } else if stats.best_fitness < 1e-10 {
                    format!("{:.6e} (very small)", stats.best_fitness)
                } else {
                    format!("{:.6e}", stats.best_fitness)
                };
                println!(
                    "Gen {:4} | Best: {} | TRUE: {:3}% | LIMIT: {:3}% | FALSE: {:3}%",
                    ga.generation,
                    best_display,
                    (stats.count_true * 100) / POPULATION_SIZE,
                    (stats.count_limit * 100) / POPULATION_SIZE,
                    (stats.count_false * 100) / POPULATION_SIZE
                );
            }


            if ga.has_converged() {
                println!("✓ Converged at generation {}!", ga.generation);
                break;
            }
        }


        let stats = ga.get_statistics();
        let (best_fitness, best_individual_from_true) = if !ga.true_pool.is_empty() {
            let best = ga.true_pool
                .iter()
                .min_by(|a, b| {
                    a.fitness.get_value()
                        .partial_cmp(&b.fitness.get_value())
                        .unwrap()
                });
            let fitness = best.map(|b| b.fitness.get_value()).unwrap_or(f32::MAX);
            (fitness, best.cloned())
        } else {
            let fitness = ga.best_ever.as_ref()
                .map(|b| b.fitness.get_value())
                .unwrap_or(f32::MAX);
            (fitness, ga.best_ever.clone())
        };

        let best_category = best_individual_from_true.as_ref()
            .map(|b| format!("{}", b.category))
            .unwrap_or_else(|| "NONE".to_string());

        let result = RunResult {
            run_number: run + 1,
            best_fitness,
            best_category,
            generations: ga.generation,
            final_true_count: stats.count_true,
            final_limit_count: stats.count_limit,
            final_false_count: stats.count_false,
            converged: ga.has_converged(),
        };

        println!("\nRun {} Summary:", run + 1);
        println!("  Best Fitness: {:.6e} [{}]", result.best_fitness, result.best_category);


        if let Some(ref best) = best_individual_from_true {
            print!("  Best X: [");
            for (i, x) in best.decoded_x.iter().enumerate() {
                if i > 0 { print!(", "); }
                let x_val = x.get_value();

                if x_val.abs() < 1e-6 {
                    print!("{:.10e}", x_val);
                } else {
                    print!("{:.6}", x_val);
                }
            }
            println!("]");


            let actual_fitness = best.fitness.get_value();
            if actual_fitness == 0.0 {
                println!("  ⚠️  Fitness is exactly 0.0 - verifying calculation...");

                let mut manual_sum = 0.0_f32;
                let mut all_zero = true;
                for (i, x) in best.decoded_x.iter().enumerate() {
                    let x_val = x.get_value();
                    if x_val != 0.0 {
                        all_zero = false;
                    }
                    let coeff = 10.0_f32.powi(i as i32);
                    let term = coeff * x_val * x_val;
                    manual_sum += term;
                    if term != 0.0 {
                        println!("    Term[{}]: coeff={}, x={:.15e}, x²={:.15e}, term={:.15e}",
                                i, coeff, x_val, x_val*x_val, term);
                    }
                }
                println!("  ℹ️  Manual calculation: {:.15e}", manual_sum);


                let mut can_be_zero = false;
                let max_int = (1u64 << BITS_PER_DIMENSION) - 1;
                for dim in 0..DIMENSION {
                    let start = dim * BITS_PER_DIMENSION;
                    let end = start + BITS_PER_DIMENSION;
                    let bits = &best.chromosome[start..end];
                    let mut int_val = 0u32;
                    for bit in bits.iter() {
                        int_val = (int_val << 1) | (bit.get_value() as u32);
                    }
                    let normalized = int_val as f32 / max_int as f32;
                    let scaled = X_MIN + normalized * (X_MAX - X_MIN);
                    if scaled == 0.0 {
                        can_be_zero = true;
                        println!("    Dim[{}]: int={}, normalized={:.15e}, scaled={:.15e} (EXACTLY 0.0!)",
                                dim, int_val, normalized, scaled);
                    }
                }

                if all_zero && !can_be_zero {
                    println!("  ⚠️  X values are 0.0 but chromosome CANNOT decode to 0.0 - BUG DETECTED!");
                } else if all_zero && can_be_zero {
                    println!("  ✓ All X values are exactly 0.0 (global minimum found!)");
                } else {
                    println!("  ℹ️  X values are very close to 0 (floating point precision)");
                }
            } else if actual_fitness < 1e-10 {
                println!("  ℹ️  Fitness is very small: {:.15e}", actual_fitness);
            }
        }

        println!("  Generations: {}", result.generations);
        println!("  Final Pools: TRUE={} LIMIT={} FALSE={}",
                 result.final_true_count, result.final_limit_count, result.final_false_count);
        println!("  Status: {}\n", if result.converged { "✓ CONVERGED" } else { "⧗ INCOMPLETE" });

        results.push(result);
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
        let mut rng = rand::rng();

        match choice {
            1 => {
                println!("\n✓ Promoting ALL LIMIT → TRUE (phase-2 cohort only)...");
                let (promoted, to_true, to_false) =
                    build_promoted_from_limit(&limit_snapshot, 100, &mut rng);
                println!("  Promoted: {} | Discarded: {}", to_true, to_false);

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
                    &mut rng,
                );
                println!("  Promoted: {} | Discarded: {}", to_true, to_false);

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

fn print_final_statistics(results: &[RunResult]) {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!("║         TRIADIC GA - FINAL STATISTICS ({} RUNS)                  ║", RUNS);
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");


    let all_fitness: Vec<f32> = results.iter().map(|r| r.best_fitness).collect();
    let all_generations: Vec<usize> = results.iter().map(|r| r.generations).collect();


    let best_value = all_fitness.iter().cloned().fold(f32::INFINITY, f32::min);
    let worst_value = all_fitness.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mean_value = all_fitness.iter().sum::<f32>() / all_fitness.len() as f32;
    let std_dev = (all_fitness.iter().map(|&x| (x - mean_value).powi(2)).sum::<f32>()
                   / all_fitness.len() as f32).sqrt();


    let all_distances: Vec<f32> = all_fitness.iter().map(|&x| (x - GLOBAL_MINIMUM).abs()).collect();
    let min_distance = all_distances.iter().cloned().fold(f32::INFINITY, f32::min);
    let max_distance = all_distances.iter().cloned().fold(f32::NEG_INFINITY, f32::max);
    let mean_distance = all_distances.iter().sum::<f32>() / all_distances.len() as f32;
    let std_distance = (all_distances.iter().map(|&x| (x - mean_distance).powi(2)).sum::<f32>()
                        / all_distances.len() as f32).sqrt();


    let min_generations = *all_generations.iter().min().unwrap();
    let max_generations = *all_generations.iter().max().unwrap();
    let mean_generations = all_generations.iter().sum::<usize>() as f32 / all_generations.len() as f32;
    let std_generations = (
        all_generations.iter().map(|&x| (x as f32 - mean_generations).powi(2)).sum::<f32>()
        / all_generations.len() as f32
    ).sqrt();


    let true_count = results.iter().filter(|r| r.best_category == "TRUE").count();
    let limit_count = results.iter().filter(|r| r.best_category == "LIMIT").count();
    let false_count = results.iter().filter(|r| r.best_category == "FALSE" || r.best_category == "NONE").count();
    let converged_count = results.iter().filter(|r| r.converged).count();


    println!("================ Final Metrics (F1 - Triadic) ================");

    println!("Best Value       : {:.6e}", best_value);
    println!("Worst Value      : {:.6e}", worst_value);
    println!("Mean Value       : {:.6e}", mean_value);
    println!("Std. Value       : {:.6e}", std_dev);
    println!("Min Distance     : {:.6e}", min_distance);
    println!("Max Distance     : {:.6e}", max_distance);
    println!("Mean Distance    : {:.6e}", mean_distance);
    println!("Std. Distance    : {:.6e}", std_distance);
    println!("Min Generations  : {}", min_generations);
    println!("Max Generations  : {}", max_generations);
    println!("Mean Generations : {:.2}", mean_generations);
    println!("Std. Generations : {:.2}", std_generations);
    println!("==============================================================");

    println!("\n================ Triadic Classification Results ================");
    println!("TRUE Category    : {} runs ({:.1}%)", true_count, (true_count as f32 / RUNS as f32) * 100.0);
    println!("LIMIT Category   : {} runs ({:.1}%)", limit_count, (limit_count as f32 / RUNS as f32) * 100.0);
    println!("FALSE Category   : {} runs ({:.1}%)", false_count, (false_count as f32 / RUNS as f32) * 100.0);
    println!("Converged        : {} runs ({:.1}%)", converged_count, (converged_count as f32 / RUNS as f32) * 100.0);
    println!("==============================================================");


    let avg_true_pool = results.iter().map(|r| r.final_true_count).sum::<usize>() as f32 / RUNS as f32;
    let avg_limit_pool = results.iter().map(|r| r.final_limit_count).sum::<usize>() as f32 / RUNS as f32;
    let avg_false_pool = results.iter().map(|r| r.final_false_count).sum::<usize>() as f32 / RUNS as f32;

    println!("\n================ Average Pool Distribution ================");
    println!("Avg TRUE Pool    : {:.1} individuals ({:.1}%)", avg_true_pool, (avg_true_pool / POPULATION_SIZE as f32) * 100.0);
    println!("Avg LIMIT Pool   : {:.1} individuals ({:.1}%)", avg_limit_pool, (avg_limit_pool / POPULATION_SIZE as f32) * 100.0);
    println!("Avg FALSE Pool   : {:.1} individuals ({:.1}%)", avg_false_pool, (avg_false_pool / POPULATION_SIZE as f32) * 100.0);
    println!("==============================================================\n");


    if let Some(best_run) = results.iter().min_by(|a, b| {
        a.best_fitness.partial_cmp(&b.best_fitness).unwrap()
    }) {
        println!("Best Run: #{} | Fitness: {:.6e} | Category: {} | Generations: {}",
                 best_run.run_number, best_run.best_fitness, best_run.best_category, best_run.generations);
    }
    println!();
}
