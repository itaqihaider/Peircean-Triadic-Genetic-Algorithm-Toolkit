mod triadic_peircean_ga;

use triadic_peircean_ga::run_triadic_peircean_ga;

fn main() {
    println!("\n🚀 Starting Triadic Peircean Genetic Algorithm");
    println!("🔬 Advanced Implementation with:");
    println!("   • Three Pools (TRUE/LIMIT/FALSE) with internal clustering");
    println!("   • Triadic chromosomes (Vec<TU8>) with T/F/L degrees");
    println!("   • Triadic fitness (TF32)");
    println!("   • Separate distance metrics (bit + degree)");
    println!("   • Cluster purity-based evolution");
    println!("   • Cross-pool champion breeding");
    println!("   • Degree-based parameter tuning");
    println!("   • Random stumping initialization");
    println!("   • Pool-based convergence criteria\n");

    let results = run_triadic_peircean_ga();

    println!("\n✅ Triadic Peircean GA completed successfully!");
    println!("📊 Total runs: {}", results.len());
}
