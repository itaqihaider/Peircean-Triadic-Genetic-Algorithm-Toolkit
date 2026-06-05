extern crate triadic_rust;

use triadic_rust::data_types::t_u8::TU8;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::t_enum::Degree;
use std::time::Instant;

fn main() {
    println!("Testing triadic library performance...\n");

    let start = Instant::now();
    let mut rng = rand::thread_rng();

    for i in 0..10 {
        let chromosome_len = 160;
        let mut chromosome = Vec::with_capacity(chromosome_len);

        for _ in 0..chromosome_len {
            use rand::Rng;
            let bit = if rng.gen::<bool>() { 1 } else { 0 };
            let degree = Degree::T;
            chromosome.push(TU8::new(bit, Triadic::new(degree)));
        }

        if i == 0 {
            println!("Chromosome created: {} bits", chromosome.len());
        }
    }

    let elapsed = start.elapsed();
    println!("\nCreated 10 chromosomes in: {:?}", elapsed);
    println!("Per chromosome: {:?}", elapsed / 10);
}
