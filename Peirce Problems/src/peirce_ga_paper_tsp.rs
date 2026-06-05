extern crate triadic_rust;
use triadic_rust::data_types::t_f32::TF32;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::t_enum::Degree;

use rand::Rng;
use rand::seq::SliceRandom;

use benchmark_common::paper_max_generations;
use crate::tsp_problem::TSPProblem;

const POPULATION_SIZE: usize = 200;
const CROSSOVER_RATE: f32 = 1.0;
const BASE_MUTATION_RATE: f32 = 0.20;
const DEFAULT_MAX_GEN: usize = 5000;
const TOURNAMENT_SIZE: usize = 3;
const CLUSTER_RADIUS: f32 = 3.0;

const EXCELLENT_FITNESS: f32 = 3400.0;
const GOOD_FITNESS: f32 = 3600.0;
const POOR_FITNESS: f32 = 4500.0;


#[derive(Clone, Debug, PartialEq)]
pub enum PoolCategory { True, Limit, False }

#[derive(Clone)]
pub struct TSPIndividual {
    pub route: Vec<usize>,
    pub route_degrees: Vec<Triadic>,
    pub fitness: TF32,
    pub category: PoolCategory,
}

impl TSPIndividual {
    pub fn new_random(rng: &mut impl Rng, n: usize) -> Self {
        let mut route: Vec<usize> = (0..n).collect();
        route.shuffle(rng);
        let route_degrees: Vec<Triadic> = (0..n)
            .map(|_| {
                let r = rng.gen::<f32>();
                Triadic::new(if r < 0.33 { Degree::T } else if r < 0.66 { Degree::L } else { Degree::F })
            })
            .collect();
        TSPIndividual {
            route,
            route_degrees,
            fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
            category: PoolCategory::Limit,
        }
    }

    pub fn evaluate(&mut self, problem: &TSPProblem) {
        let d = problem.calculate_tour_distance(&self.route);
        let deg = if d < EXCELLENT_FITNESS { Degree::T } else if d < GOOD_FITNESS { Degree::L } else { Degree::F };
        self.fitness = TF32::new(d, Triadic::new(deg));
    }

    pub fn classify(&mut self, best: f32, worst: f32) {
        let v = self.fitness.get_value();
        let deg = self.fitness.get_degree().get_value();

        if v < EXCELLENT_FITNESS {
            self.category = PoolCategory::True;
            return;
        }

        let range = worst - best;
        if range > 1e-6 {
            let pct = (v - best) / range;
            if pct < 0.3 {
                self.category = match deg {
                    Degree::F => PoolCategory::Limit,
                    _ => PoolCategory::True,
                };
            } else if pct < 0.7 {
                self.category = match deg {
                    Degree::F => PoolCategory::False,
                    _ => PoolCategory::Limit,
                };
            } else {
                self.category = match deg {
                    Degree::T => PoolCategory::Limit,
                    _ => PoolCategory::False,
                };
            }
        } else {
            self.category = match deg {
                Degree::T => PoolCategory::True,
                Degree::L => PoolCategory::Limit,
                Degree::F => PoolCategory::False,
            };
        }

        if v > POOR_FITNESS {
            self.category = PoolCategory::False;
        }
    }
}


#[derive(Clone)]
struct Cluster {
    members: Vec<TSPIndividual>,
}

fn route_distance(a: &[usize], b: &[usize]) -> f32 {
    a.iter().zip(b.iter()).filter(|(x, y)| x != y).count() as f32
}

fn build_clusters(pool: &[TSPIndividual], radius: f32) -> Vec<Cluster> {
    let mut clusters = Vec::new();
    let mut remaining = pool.to_vec();

    while !remaining.is_empty() {
        let ci = remaining.iter().enumerate()
            .min_by(|a, b| a.1.fitness.get_value().partial_cmp(&b.1.fitness.get_value()).unwrap())
            .map(|(i, _)| i).unwrap();

        let center = remaining.remove(ci);
        let mut members = vec![center.clone()];
        let mut to_remove = Vec::new();
        for (i, ind) in remaining.iter().enumerate() {
            if route_distance(&center.route, &ind.route) <= radius {
                members.push(ind.clone());
                to_remove.push(i);
            }
        }
        for &i in to_remove.iter().rev() {
            remaining.remove(i);
        }
        clusters.push(Cluster { members });
    }
    clusters
}


fn order_crossover(p1: &TSPIndividual, p2: &TSPIndividual, rng: &mut impl Rng) -> TSPIndividual {
    let n = p1.route.len();
    let a = rng.gen_range(0..n);
    let b = rng.gen_range(a..=n);

    let mut cr = vec![usize::MAX; n];
    let mut cd = vec![Triadic::new(Degree::L); n];

    for i in a..b {
        cr[i] = p1.route[i];
        cd[i] = p1.route_degrees[i].copy();
    }

    let mut idx = b % n;
    for &city in &p2.route {
        if !cr.contains(&city) {
            while cr[idx] != usize::MAX { idx = (idx + 1) % n; }
            cr[idx] = city;
            cd[idx] = p2.route_degrees[p2.route.iter().position(|&x| x == city).unwrap()].copy();
            idx = (idx + 1) % n;
        }
    }

    TSPIndividual {
        route: cr, route_degrees: cd,
        fitness: TF32::new(f32::INFINITY, Triadic::new(Degree::L)),
        category: PoolCategory::Limit,
    }
}

fn swap_mutation(ind: &mut TSPIndividual, rate: f32, rng: &mut impl Rng) {
    if rng.gen::<f32>() < rate {
        let n = ind.route.len();
        let i = rng.gen_range(0..n);
        let j = rng.gen_range(0..n);
        ind.route.swap(i, j);
        ind.route_degrees.swap(i, j);
    }
}

fn tournament_select<'a>(pool: &'a [TSPIndividual], rng: &mut impl Rng) -> &'a TSPIndividual {
    let mut best = rng.gen_range(0..pool.len());
    for _ in 1..TOURNAMENT_SIZE.min(pool.len()) {
        let idx = rng.gen_range(0..pool.len());
        if pool[idx].fitness.get_value() < pool[best].fitness.get_value() {
            best = idx;
        }
    }
    &pool[best]
}


pub struct PeirceGAPaperTSP {
    pub true_pool: Vec<TSPIndividual>,
    pub limit_pool: Vec<TSPIndividual>,
    pub false_pool: Vec<TSPIndividual>,
    pub generation: usize,
    pub best_ever: Option<TSPIndividual>,
    pub stagnation_count: usize,
    pub problem: TSPProblem,
    pub fitness_history: Vec<f32>,
    pub stagnation_points: Vec<usize>,
}

impl PeirceGAPaperTSP {
    pub fn new(problem: TSPProblem) -> Self {
        PeirceGAPaperTSP {
            true_pool: Vec::new(),
            limit_pool: Vec::new(),
            false_pool: Vec::new(),
            generation: 0,
            best_ever: None,
            stagnation_count: 0,
            problem,
            fitness_history: Vec::new(),
            stagnation_points: Vec::new(),
        }
    }

    pub fn initialize(&mut self, rng: &mut impl Rng) {
        let mut pop: Vec<TSPIndividual> = (0..POPULATION_SIZE)
            .map(|_| {
                let mut ind = TSPIndividual::new_random(rng, self.problem.num_cities);
                ind.evaluate(&self.problem);
                ind
            })
            .collect();

        let (best, worst) = fitness_range(&pop);
        for ind in &mut pop {
            ind.classify(best, worst);
        }
        for ind in pop {
            self.assign(ind);
        }
        self.update_best();
    }

    fn assign(&mut self, ind: TSPIndividual) {
        match ind.category {
            PoolCategory::True  => self.true_pool.push(ind),
            PoolCategory::Limit => self.limit_pool.push(ind),
            PoolCategory::False => self.false_pool.push(ind),
        }
    }

    fn all_individuals(&self) -> Vec<&TSPIndividual> {
        self.true_pool.iter()
            .chain(self.limit_pool.iter())
            .chain(self.false_pool.iter())
            .collect()
    }

    fn update_best(&mut self) {
        if let Some(best) = self.all_individuals().into_iter()
            .min_by(|a, b| a.fitness.get_value().partial_cmp(&b.fitness.get_value()).unwrap())
        {
            let improved = match &self.best_ever {
                None => true,
                Some(cur) => best.fitness.get_value() < cur.fitness.get_value(),
            };
            if improved {
                self.best_ever = Some(best.clone());
                self.stagnation_count = 0;
            } else {
                self.stagnation_count += 1;
                if self.stagnation_count == 1 {
                    self.stagnation_points.push(self.generation);
                }
            }
        }
        let v = self.best_ever.as_ref().map(|b| b.fitness.get_value()).unwrap_or(f32::INFINITY);
        self.fitness_history.push(v);
    }

    fn mutation_rate_for(cat: &PoolCategory) -> f32 {
        match cat {
            PoolCategory::True  => 0.05,
            PoolCategory::Limit => BASE_MUTATION_RATE,
            PoolCategory::False => 0.60,
        }
    }

    fn evolve_pool(pool: &[TSPIndividual], cat: &PoolCategory, problem: &TSPProblem, rng: &mut impl Rng) -> (Vec<TSPIndividual>, Vec<TSPIndividual>) {
        if pool.is_empty() {
            return (Vec::new(), Vec::new());
        }

        let clusters = build_clusters(pool, CLUSTER_RADIUS);
        let mr = Self::mutation_rate_for(cat);

        let mut all_offspring = Vec::new();
        let mut champions = Vec::new();

        for cluster in &clusters {
            let n_off = cluster.members.len();
            for _ in 0..n_off {
                let p1 = tournament_select(&cluster.members, rng);
                let p2 = tournament_select(&cluster.members, rng);

                let mut child = if rng.gen::<f32>() < CROSSOVER_RATE {
                    order_crossover(p1, p2, rng)
                } else {
                    p1.clone()
                };
                swap_mutation(&mut child, mr, rng);
                child.evaluate(problem);
                all_offspring.push(child);
            }

            let champ = cluster.members.iter()
                .min_by(|a, b| a.fitness.get_value().partial_cmp(&b.fitness.get_value()).unwrap())
                .unwrap().clone();
            champions.push(champ);
        }

        (all_offspring, champions)
    }

    pub fn evolve(&mut self, rng: &mut impl Rng) {
        self.generation += 1;

        let (mut off_t, mut champs_t) = Self::evolve_pool(&self.true_pool,  &PoolCategory::True,  &self.problem, rng);
        let (mut off_l, mut champs_l) = Self::evolve_pool(&self.limit_pool, &PoolCategory::Limit, &self.problem, rng);
        let (mut off_f, mut champs_f) = Self::evolve_pool(&self.false_pool, &PoolCategory::False, &self.problem, rng);


        let mut all_champs = Vec::new();
        all_champs.append(&mut champs_t);
        all_champs.append(&mut champs_l);
        all_champs.append(&mut champs_f);

        let mut cross_offspring = Vec::new();
        if all_champs.len() >= 2 {
            for _ in 0..all_champs.len().min(14) {
                let p1 = tournament_select(&all_champs, rng);
                let p2 = tournament_select(&all_champs, rng);
                let mut child = order_crossover(p1, p2, rng);
                swap_mutation(&mut child, BASE_MUTATION_RATE, rng);
                child.evaluate(&self.problem);
                cross_offspring.push(child);
            }
        }


        let n_random = (POPULATION_SIZE as f32 * 0.05) as usize;
        let mut randoms: Vec<TSPIndividual> = (0..n_random)
            .map(|_| {
                let mut ind = TSPIndividual::new_random(rng, self.problem.num_cities);
                ind.evaluate(&self.problem);
                ind
            })
            .collect();


        let mut next_pop = Vec::new();
        next_pop.append(&mut off_t);
        next_pop.append(&mut off_l);
        next_pop.append(&mut off_f);
        next_pop.append(&mut cross_offspring);
        next_pop.append(&mut randoms);


        if let Some(ref best) = self.best_ever {
            next_pop.push(best.clone());
        }

        next_pop.sort_by(|a, b| a.fitness.get_value().partial_cmp(&b.fitness.get_value()).unwrap());
        next_pop.truncate(POPULATION_SIZE);


        let (best, worst) = fitness_range(&next_pop);

        self.true_pool.clear();
        self.limit_pool.clear();
        self.false_pool.clear();

        for mut ind in next_pop {
            ind.classify(best, worst);
            self.assign(ind);
        }

        self.update_best();
    }

    pub fn has_converged(&self) -> bool {
        self.generation >= paper_max_generations(DEFAULT_MAX_GEN)
    }

    pub fn best_fitness(&self) -> f32 {
        self.best_ever.as_ref().map(|b| b.fitness.get_value()).unwrap_or(f32::INFINITY)
    }

    pub fn pool_sizes(&self) -> (usize, usize, usize) {
        (self.true_pool.len(), self.limit_pool.len(), self.false_pool.len())
    }


    pub fn true_pool_best_fitness(&self) -> f32 {
        self.true_pool
            .iter()
            .map(|i| i.fitness.get_value())
            .fold(f32::INFINITY, f32::min)
    }


    pub fn phase1_snapshot(&self) -> (f32, Vec<TSPIndividual>, Vec<f32>, Vec<usize>) {
        (
            self.true_pool_best_fitness(),
            self.limit_pool.clone(),
            self.fitness_history.clone(),
            self.stagnation_points.clone(),
        )
    }


    pub fn run_phase2_promoted(
        &mut self,
        mut promoted: Vec<TSPIndividual>,
        rng: &mut impl Rng,
    ) -> (f32, Vec<f32>) {
        if promoted.is_empty() {
            let b = self
                .best_ever
                .as_ref()
                .map(|x| x.fitness.get_value())
                .unwrap_or(f32::INFINITY);
            return (b, Vec::new());
        }

        let phase1_best = self.true_pool_best_fitness();
        let p2_gens = (paper_max_generations(DEFAULT_MAX_GEN) / 2).max(50);
        let mut p2_history = Vec::new();

        while promoted.len() < POPULATION_SIZE / 4 {
            let mut ind = TSPIndividual::new_random(rng, self.problem.num_cities);
            ind.evaluate(&self.problem);
            promoted.push(ind);
        }

        let mut best = promoted
            .iter()
            .map(|i| i.fitness.get_value())
            .fold(f32::INFINITY, f32::min)
            .min(phase1_best);

        for _ in 0..p2_gens {
            let clusters = build_clusters(&promoted, CLUSTER_RADIUS);
            let mut next = Vec::new();
            let mut champs = Vec::new();
            for cluster in &clusters {
                let n_off = cluster.members.len().max(1);
                for _ in 0..n_off {
                    let p1 = &cluster.members[rng.gen_range(0..cluster.members.len())];
                    let p2 = &cluster.members[rng.gen_range(0..cluster.members.len())];
                    let mut child = if rng.gen::<f32>() < CROSSOVER_RATE {
                        order_crossover(p1, p2, rng)
                    } else {
                        p1.clone()
                    };
                    swap_mutation(&mut child, 0.05, rng);
                    child.evaluate(&self.problem);
                    next.push(child);
                }
                let champ = cluster
                    .members
                    .iter()
                    .min_by(|a, b| {
                        a.fitness
                            .get_value()
                            .partial_cmp(&b.fitness.get_value())
                            .unwrap()
                    })
                    .unwrap()
                    .clone();
                champs.push(champ);
            }
            if champs.len() >= 2 {
                for _ in 0..champs.len().min(8) {
                    let p1 = &champs[rng.gen_range(0..champs.len())];
                    let p2 = &champs[rng.gen_range(0..champs.len())];
                    let mut child = order_crossover(p1, p2, rng);
                    swap_mutation(&mut child, 0.05, rng);
                    child.evaluate(&self.problem);
                    next.push(child);
                }
            }
            next.sort_by(|a, b| {
                a.fitness
                    .get_value()
                    .partial_cmp(&b.fitness.get_value())
                    .unwrap()
            });
            next.truncate(POPULATION_SIZE);
            promoted = next;
            if let Some(b) = promoted.first() {
                let v = b.fitness.get_value();
                if v < best {
                    best = v;
                }
            }
            p2_history.push(best);
        }

        (best, p2_history)
    }
}

fn fitness_range(pop: &[TSPIndividual]) -> (f32, f32) {
    let best = pop.iter().map(|i| i.fitness.get_value()).fold(f32::INFINITY, f32::min);
    let worst = pop.iter().map(|i| i.fitness.get_value()).fold(f32::NEG_INFINITY, f32::max);
    (best, worst)
}
