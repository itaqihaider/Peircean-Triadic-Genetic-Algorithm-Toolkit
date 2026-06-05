#!/bin/bash

echo "═══════════════════════════════════════════════════════════════════"
echo "PARAMETER VERIFICATION"
echo "═══════════════════════════════════════════════════════════════════"
echo ""
echo "Checking if parameters match..."
echo ""

# Extract parameters from both files
echo "Classical GA Parameters:"
grep -E "const (POPULATION_SIZE|CROSSOVER_RATE|MUTATION_RATE|NUM_CROSSOVER_POINTS|MAX_GENERATIONS|STOP_COUNT|TOURNAMENT_SIZE|DIMENSION|X_MIN|X_MAX|RUNS|BITS_PER_DIMENSION)" src/main.rs | head -12

echo ""
echo "Triadic GA Parameters:"
grep -E "const (POPULATION_SIZE|CROSSOVER_RATE|MUTATION_RATE|NUM_CROSSOVER_POINTS|MAX_GENERATIONS|STOP_COUNT|TOURNAMENT_SIZE|DIMENSION|X_MIN|X_MAX|RUNS|BITS_PER_DIMENSION)" src/triadic_ga.rs | head -12

echo ""
echo "═══════════════════════════════════════════════════════════════════"
echo "RUNNING CLASSICAL GA"
echo "═══════════════════════════════════════════════════════════════════"
echo ""

# Run classical GA and save output
cargo run --bin classical_ga 2>&1 | tee classical_results.txt

echo ""
echo "═══════════════════════════════════════════════════════════════════"
echo "RUNNING TRIADIC GA"
echo "═══════════════════════════════════════════════════════════════════"
echo ""

# Run triadic GA and save output
cargo run --bin triadic_ga 2>&1 | tee triadic_results.txt

echo ""
echo "═══════════════════════════════════════════════════════════════════"
echo "COMPARISON SUMMARY"
echo "═══════════════════════════════════════════════════════════════════"
echo ""

# Extract statistics from classical GA
echo "Classical GA Statistics:"
grep -A 12 "Final Metrics" classical_results.txt | tail -12

echo ""
echo "Triadic GA Statistics:"
grep -A 20 "Overall Statistics" triadic_results.txt | tail -20
