use rand::{thread_rng, Rng};

#[derive(Debug, Clone)]
struct Individual {
    genes: Vec<bool>,
    fitness: f64,
}

#[derive(Debug, Clone)]
struct Cluster {
    center: Vec<bool>,
    members: Vec<Individual>,
}

#[derive(Debug, Clone)]
struct RunResult {
    sphere_value: f64,
    solution: Vec<f64>,
    generations: usize,
    num_clusters: usize,
    distance_from_optimum: f64,
}

struct PeirceanGA {
    population: Vec<Individual>,
    clusters: Vec<Cluster>,
    generation: usize,
    best_sphere_value: f64,
    best_individual: Individual,
    stagnation_count: usize,

    population_size: usize,
    chromosome_length: usize,
    dimensions: usize,
    bits_per_variable: usize,
    crossover_rate: f64,
    crossover_points: usize,
    cluster_radius: f64,
    mutation_rate: f64,
    max_generations: usize,
    stop_count: usize,
    target_sphere_value: f64,
    domain_min: f64,
    domain_max: f64,
}

impl PeirceanGA {
    fn new() -> Self {
        let dimensions = 5;
        let bits_per_variable = 32;
        let chromosome_length = dimensions * bits_per_variable;

        Self {
            population: Vec::new(),
            clusters: Vec::new(),
            generation: 0,
            best_sphere_value: f64::INFINITY,
            best_individual: Individual {
                genes: vec![false; chromosome_length],
                fitness: f64::INFINITY
            },
            stagnation_count: 0,

            population_size: 200,
            chromosome_length,
            dimensions,
            bits_per_variable,
            crossover_rate: 0.7,
            crossover_points: 4,
            cluster_radius: 3.0,
            mutation_rate: 0.2,
            max_generations: 10000,
            stop_count: 500,
            target_sphere_value: 0.00001,
            domain_min: -10.0,
            domain_max: 10.0,
        }
    }

    fn reset(&mut self) {
        self.population.clear();
        self.clusters.clear();
        self.generation = 0;
        self.best_sphere_value = f64::INFINITY;
        self.best_individual = Individual {
            genes: vec![false; self.chromosome_length],
            fitness: f64::INFINITY
        };
        self.stagnation_count = 0;
        self.cluster_radius = 3.0;
        self.mutation_rate = 0.2;
    }

    fn binary_to_real(&self, binary: &[bool]) -> f64 {
        if binary.len() != self.bits_per_variable {
            return 0.0;
        }

        let mut value: u64 = 0;
        for (i, &bit) in binary.iter().enumerate() {
            if bit {
                value |= 1 << i;
            }
        }

        let max_value = (1u64 << self.bits_per_variable) - 1;
        let normalized = value as f64 / max_value as f64;
        self.domain_min + normalized * (self.domain_max - self.domain_min)
    }

    fn decode_chromosome(&self, genes: &[bool]) -> Vec<f64> {
        let mut values = Vec::new();
        for i in 0..self.dimensions {
            let start = i * self.bits_per_variable;
            let end = start + self.bits_per_variable;
            let segment = &genes[start..end];
            values.push(self.binary_to_real(segment));
        }
        values
    }

    fn sphere_function(&self, x: &[f64]) -> f64 {
        x.iter().map(|&xi| xi * xi).sum()
    }


    fn evaluate_fitness(&self, genes: &[bool]) -> f64 {
        let x = self.decode_chromosome(genes);
        self.sphere_function(&x)
    }

    fn calculate_distance_from_optimum(&self, genes: &[bool]) -> f64 {
        let solution = self.decode_chromosome(genes);
        solution.iter().map(|&x| x * x).sum::<f64>().sqrt()
    }

    fn generate_random_initial_population(&mut self) {
        let mut rng = thread_rng();
        self.population.clear();

        for _ in 0..self.population_size {
            let genes: Vec<bool> = (0..self.chromosome_length)
                .map(|_| rng.gen_bool(0.5))
                .collect();
            let fitness = self.evaluate_fitness(&genes);

            let individual = Individual { genes, fitness };
            if individual.fitness < self.best_sphere_value {
                self.best_sphere_value = individual.fitness;
                self.best_individual = individual.clone();
            }

            self.population.push(individual);
        }
    }


    fn stopping_criteria_met(&self) -> bool {

        if self.best_sphere_value <= self.target_sphere_value {
            return true;
        }


        if self.generation >= self.max_generations {
            return true;
        }


        if self.generation > 1000 && self.stagnation_count >= self.stop_count {
            return true;
        }

        false
    }

    fn parameter_tuning(&mut self) {

        if self.generation <= 1000 {
            let progress = self.generation as f64 / 1000.0;
            self.mutation_rate = 0.2 * (0.02 / 0.2_f64).powf(progress);
        } else {
            self.mutation_rate = 0.02;
        }


        let num_clusters = self.clusters.len();
        if num_clusters < 2 {
            self.cluster_radius *= 0.95;
        } else if num_clusters > 6 {
            self.cluster_radius *= 1.05;
        }

        self.cluster_radius = self.cluster_radius.max(0.5).min(10.0);
    }

    fn cluster_analysis(&mut self) {
        self.clusters.clear();
        let mut remaining_population = self.population.clone();

        while !remaining_population.is_empty() {

            let center_idx = remaining_population.iter()
                .enumerate()
                .min_by(|a, b| a.1.fitness.partial_cmp(&b.1.fitness).unwrap())
                .map(|(i, _)| i)
                .unwrap();

            let cluster_center = remaining_population[center_idx].clone();
            remaining_population.remove(center_idx);

            let mut cluster_members = vec![cluster_center.clone()];
            let mut indices_to_remove = Vec::new();

            for (i, individual) in remaining_population.iter().enumerate() {
                let distance = self.hamming_distance(&cluster_center.genes, &individual.genes);
                if distance <= self.cluster_radius {
                    cluster_members.push(individual.clone());
                    indices_to_remove.push(i);
                }
            }

            for &i in indices_to_remove.iter().rev() {
                remaining_population.remove(i);
            }

            self.clusters.push(Cluster {
                center: cluster_center.genes,
                members: cluster_members,
            });
        }
    }

    fn hamming_distance(&self, a: &[bool], b: &[bool]) -> f64 {
        a.iter().zip(b.iter())
            .map(|(x, y)| if x != y { 1.0 } else { 0.0 })
            .sum::<f64>()
    }

    fn uniform_random_selection<'a>(&self, cluster: &'a Cluster) -> &'a Individual {
        let mut rng = thread_rng();
        &cluster.members[rng.gen_range(0..cluster.members.len())]
    }

    fn multi_point_crossover(&self, parent1: &Individual, parent2: &Individual) -> Individual {
        let mut rng = thread_rng();
        let mut offspring_genes = vec![false; self.chromosome_length];

        let mut crossover_points: Vec<usize> = (0..self.crossover_points)
            .map(|_| rng.gen_range(1..self.chromosome_length))
            .collect();
        crossover_points.sort();
        crossover_points.dedup();

        let mut use_parent1 = true;
        let mut point_index = 0;

        for i in 0..self.chromosome_length {
            if point_index < crossover_points.len() && i >= crossover_points[point_index] {
                use_parent1 = !use_parent1;
                point_index += 1;
            }

            offspring_genes[i] = if use_parent1 {
                parent1.genes[i]
            } else {
                parent2.genes[i]
            };
        }

        let fitness = self.evaluate_fitness(&offspring_genes);
        Individual { genes: offspring_genes, fitness }
    }


    fn mutate(&self, individual: &Individual) -> Individual {
        let mut mutated_genes = individual.genes.clone();
        let mut rng = thread_rng();

        for i in 0..self.chromosome_length {
            if rng.gen_bool(self.mutation_rate) {
                mutated_genes[i] = !mutated_genes[i];
            }
        }

        let fitness = self.evaluate_fitness(&mutated_genes);
        Individual { genes: mutated_genes, fitness }
    }

    fn intra_cluster_evolution(&self, cluster: &Cluster) -> (Vec<Individual>, Individual) {
        let cluster_size = cluster.members.len();

        if cluster_size == 0 {
            let mut rng = thread_rng();
            let genes: Vec<bool> = (0..self.chromosome_length)
                .map(|_| rng.gen_bool(0.5))
                .collect();
            let fitness = self.evaluate_fitness(&genes);
            let ind = Individual { genes, fitness };
            return (vec![ind.clone()], ind);
        }

        let mut new_generation = Vec::new();
        let mut non_parents = Vec::new();
        let mut rng = thread_rng();


        for _ in 0..cluster_size {
            if rng.gen_bool(self.crossover_rate) {
                let parent1 = self.uniform_random_selection(cluster);
                let parent2 = self.uniform_random_selection(cluster);
                let offspring = self.multi_point_crossover(parent1, parent2);
                let mutated = self.mutate(&offspring);
                new_generation.push(mutated);
            } else {
                let parent = self.uniform_random_selection(cluster);
                let mutated = self.mutate(parent);
                non_parents.push(mutated);
            }
        }


        new_generation.extend(non_parents);
        new_generation.sort_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap());

        let next_gen: Vec<Individual> = new_generation.into_iter()
            .take(cluster_size)
            .collect();

        let fittest = next_gen.first().unwrap().clone();

        (next_gen, fittest)
    }

    fn inter_cluster_evolution(&self, cluster_fittest: &[Individual]) -> Vec<Individual> {
        let num_champions = cluster_fittest.len();

        if num_champions < 2 {
            return cluster_fittest.to_vec();
        }

        let mut new_champions = Vec::new();
        let mut rng = thread_rng();

        for _ in 0..num_champions {
            if rng.gen_bool(self.crossover_rate) {
                let parent1_idx = rng.gen_range(0..num_champions);
                let parent2_idx = rng.gen_range(0..num_champions);

                let offspring = self.multi_point_crossover(
                    &cluster_fittest[parent1_idx],
                    &cluster_fittest[parent2_idx]
                );
                let mutated = self.mutate(&offspring);
                new_champions.push(mutated);
            } else {
                let parent_idx = rng.gen_range(0..num_champions);
                let mutated = self.mutate(&cluster_fittest[parent_idx]);
                new_champions.push(mutated);
            }
        }


        let mut combined = cluster_fittest.to_vec();
        combined.extend(new_champions);
        combined.sort_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap());
        combined.into_iter().take(num_champions).collect()
    }

    fn add_random_individuals(&mut self) {
        let mut rng = thread_rng();
        let num_random = 1;

        for _ in 0..num_random {

            if rng.gen_bool(0.5) {
                let genes: Vec<bool> = (0..self.chromosome_length)
                    .map(|_| rng.gen_bool(0.5))
                    .collect();
                let fitness = self.evaluate_fitness(&genes);
                self.population.push(Individual { genes, fitness });
            } else {
                let mutated = self.mutate(&self.best_individual);
                self.population.push(mutated);
            }
        }
    }

    fn update_best_individual(&mut self) {
        if let Some(best) = self.population.iter()
            .min_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap()) {
            if best.fitness < self.best_sphere_value {
                self.best_sphere_value = best.fitness;
                self.best_individual = best.clone();
                self.stagnation_count = 0;
            } else {
                self.stagnation_count += 1;
            }
        }
    }

    fn run_single(&mut self, run_number: usize) -> RunResult {
        self.reset();

        self.generate_random_initial_population();

        while !self.stopping_criteria_met() {
            self.parameter_tuning();
            self.cluster_analysis();


            let mut new_population = Vec::new();
            let mut cluster_fittest = Vec::new();

            for cluster in &self.clusters {
                let (new_members, champion) = self.intra_cluster_evolution(cluster);
                new_population.extend(new_members);
                cluster_fittest.push(champion);
            }


            let evolved_champions = self.inter_cluster_evolution(&cluster_fittest);
            new_population.extend(evolved_champions);


            self.population = new_population;
            self.add_random_individuals();


            self.population.sort_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap());
            self.population.truncate(self.population_size);

            self.update_best_individual();
            self.generation += 1;

            if self.generation % 100 == 0 {
                println!("Run {}, Gen {}: Best sphere = {:.10}, Clusters = {}",
                    run_number, self.generation, self.best_sphere_value, self.clusters.len());
            }
        }

        let solution = self.decode_chromosome(&self.best_individual.genes);
        let distance = self.calculate_distance_from_optimum(&self.best_individual.genes);

        RunResult {
            sphere_value: self.best_sphere_value,
            solution,
            generations: self.generation,
            num_clusters: self.clusters.len(),
            distance_from_optimum: distance,
        }
    }
}

fn calculate_std(values: &[f64], mean: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let variance = values.iter()
        .map(|v| (v - mean).powi(2))
        .sum::<f64>() / values.len() as f64;
    variance.sqrt()
}

fn calculate_std_usize(values: &[usize], mean: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let variance = values.iter()
        .map(|&v| (v as f64 - mean).powi(2))
        .sum::<f64>() / values.len() as f64;
    variance.sqrt()
}

fn main() {
    println!("Peircean Evolutionary Algorithm - Fixed Implementation");
    println!("Matching Junaid Akhtar's paper specifications\n");

    let mut pea = PeirceanGA::new();
    let num_runs = 50;

    let mut sphere_values = Vec::new();
    let mut generation_counts = Vec::new();
    let mut distance_values = Vec::new();

    for run in 1..=num_runs {
        println!("\n=== Starting Run {} ===", run);
        let result = pea.run_single(run);

        sphere_values.push(result.sphere_value);
        generation_counts.push(result.generations);
        distance_values.push(result.distance_from_optimum);

        println!("Run {} completed: Sphere = {:.10}, Gens = {}",
            run, result.sphere_value, result.generations);
    }


    let best_value = sphere_values.iter().cloned().fold(f64::INFINITY, f64::min);
    let worst_value = sphere_values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mean_value = sphere_values.iter().sum::<f64>() / sphere_values.len() as f64;
    let std_value = calculate_std(&sphere_values, mean_value);

    let min_distance = distance_values.iter().cloned().fold(f64::INFINITY, f64::min);
    let max_distance = distance_values.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mean_distance = distance_values.iter().sum::<f64>() / distance_values.len() as f64;
    let std_distance = calculate_std(&distance_values, mean_distance);

    let min_gen = *generation_counts.iter().min().unwrap();
    let max_gen = *generation_counts.iter().max().unwrap();
    let mean_gen = generation_counts.iter().sum::<usize>() as f64 / generation_counts.len() as f64;
    let std_gen = calculate_std_usize(&generation_counts, mean_gen);

    println!("\n========================================================");
    println!("FINAL RESULTS (50 Runs) - Matching Paper Format");
    println!("========================================================");
    println!("\n{:<20} {:>15}", "Metric", "Value");
    println!("--------------------------------------------------------");
    println!("{:<20} {:>15.10}", "Best value", best_value);
    println!("{:<20} {:>15.10}", "Worst value", worst_value);
    println!("{:<20} {:>15.10}", "Mean value", mean_value);
    println!("{:<20} {:>15.10}", "Std. value", std_value);
    println!("{:<20} {:>15.10}", "Min distance", min_distance);
    println!("{:<20} {:>15.10}", "Max distance", max_distance);
    println!("{:<20} {:>15.10}", "Mean distance", mean_distance);
    println!("{:<20} {:>15.10}", "Std. distance", std_distance);
    println!("{:<20} {:>15}", "Min generations", min_gen);
    println!("{:<20} {:>15}", "Max generations", max_gen);
    println!("{:<20} {:>15.2}", "Mean generations", mean_gen);
    println!("{:<20} {:>15.2}", "Std. generations", std_gen);

    println!("\n========================================================");
    println!("Target Paper Results (Table 5, f1):");
    println!("Best value:     0");
    println!("Mean value:     0.00024567");
    println!("Mean distance:  0.00339717");
    println!("Mean gens:      1352.24");
    println!("========================================================");
}
