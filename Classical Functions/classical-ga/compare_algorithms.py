#!/usr/bin/env python3
"""
Compare Classical GA vs Triadic GA Results
Extracts statistics and shows side-by-side comparison
"""

import re
import subprocess
import sys
from pathlib import Path

def extract_statistics(text, algo_name):
    """Extract statistics from output text"""
    stats = {}
    
    # Extract Final Metrics section
    if algo_name == "Classical":
        pattern = r"================ Final Metrics \(F1\) ================\s*\n"
        pattern += r"Best Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Worst Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Mean Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Std\. Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Min Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Max Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Mean Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Std\. Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Min Generations\s*:\s*(\d+)\s*\n"
        pattern += r"Max Generations\s*:\s*(\d+)\s*\n"
        pattern += r"Mean Generations\s*:\s*([\d.]+)\s*\n"
        pattern += r"Std\. Generations\s*:\s*([\d.]+)\s*\n"
    else:  # Triadic
        pattern = r"================ Final Metrics \(F1 - Triadic\) ================\s*\n"
        pattern += r"Best Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Worst Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Mean Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Std\. Value\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Min Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Max Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Mean Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Std\. Distance\s*:\s*([\d.e+-]+)\s*\n"
        pattern += r"Min Generations\s*:\s*(\d+)\s*\n"
        pattern += r"Max Generations\s*:\s*(\d+)\s*\n"
        pattern += r"Mean Generations\s*:\s*([\d.]+)\s*\n"
        pattern += r"Std\. Generations\s*:\s*([\d.]+)\s*\n"
    
    match = re.search(pattern, text)
    if match:
        stats = {
            'best_value': float(match.group(1)),
            'worst_value': float(match.group(2)),
            'mean_value': float(match.group(3)),
            'std_value': float(match.group(4)),
            'min_distance': float(match.group(5)),
            'max_distance': float(match.group(6)),
            'mean_distance': float(match.group(7)),
            'std_distance': float(match.group(8)),
            'min_generations': int(match.group(9)),
            'max_generations': int(match.group(10)),
            'mean_generations': float(match.group(11)),
            'std_generations': float(match.group(12)),
        }
    
    return stats

def run_algorithm(binary_name, output_file):
    """Run algorithm and save output"""
    print(f"\n{'='*70}")
    print(f"Running {binary_name}...")
    print(f"{'='*70}\n")
    
    try:
        result = subprocess.run(
            ['cargo', 'run', '--bin', binary_name],
            cwd=Path(__file__).parent,
            capture_output=True,
            text=True,
            timeout=3600  # 1 hour timeout
        )
        
        output = result.stdout + result.stderr
        
        # Save to file
        with open(output_file, 'w') as f:
            f.write(output)
        
        print(f"✓ Output saved to {output_file}")
        return output
    except subprocess.TimeoutExpired:
        print(f"✗ {binary_name} timed out!")
        return None
    except Exception as e:
        print(f"✗ Error running {binary_name}: {e}")
        return None

def print_comparison(classical_stats, triadic_stats):
    """Print side-by-side comparison"""
    print("\n" + "="*70)
    print(" " * 20 + "COMPARISON RESULTS")
    print("="*70)
    
    metrics = [
        ('Best Value', 'best_value', '{:.6e}'),
        ('Worst Value', 'worst_value', '{:.6e}'),
        ('Mean Value', 'mean_value', '{:.6e}'),
        ('Std. Value', 'std_value', '{:.6e}'),
        ('Min Distance', 'min_distance', '{:.6e}'),
        ('Max Distance', 'max_distance', '{:.6e}'),
        ('Mean Distance', 'mean_distance', '{:.6e}'),
        ('Std. Distance', 'std_distance', '{:.6e}'),
        ('Min Generations', 'min_generations', '{}'),
        ('Max Generations', 'max_generations', '{}'),
        ('Mean Generations', 'mean_generations', '{:.2f}'),
        ('Std. Generations', 'std_generations', '{:.2f}'),
    ]
    
    print(f"\n{'Metric':<20} {'Classical GA':<20} {'Triadic GA':<20} {'Difference':<20}")
    print("-" * 80)
    
    for name, key, fmt in metrics:
        classical_val = classical_stats.get(key, 0)
        triadic_val = triadic_stats.get(key, 0)
        
        if isinstance(classical_val, float) and isinstance(triadic_val, float):
            diff = abs(classical_val - triadic_val)
            diff_pct = (diff / max(abs(classical_val), 1e-10)) * 100 if classical_val != 0 else 0
            diff_str = f"{diff:.6e} ({diff_pct:.2f}%)"
        else:
            diff = abs(classical_val - triadic_val)
            diff_str = f"{diff}"
        
        print(f"{name:<20} {fmt.format(classical_val):<20} {fmt.format(triadic_val):<20} {diff_str:<20}")
    
    print("\n" + "="*70)
    print("ANALYSIS:")
    print("="*70)
    
    # Best value comparison
    if classical_stats.get('best_value', float('inf')) < triadic_stats.get('best_value', float('inf')):
        print("✓ Classical GA found better best value")
    elif triadic_stats.get('best_value', float('inf')) < classical_stats.get('best_value', float('inf')):
        print("✓ Triadic GA found better best value")
    else:
        print("= Both found same best value")
    
    # Mean comparison
    if classical_stats.get('mean_value', float('inf')) < triadic_stats.get('mean_value', float('inf')):
        print("✓ Classical GA has better mean value")
    elif triadic_stats.get('mean_value', float('inf')) < classical_stats.get('mean_value', float('inf')):
        print("✓ Triadic GA has better mean value")
    else:
        print("= Both have same mean value")
    
    # Convergence speed
    if classical_stats.get('mean_generations', float('inf')) < triadic_stats.get('mean_generations', float('inf')):
        print(f"✓ Classical GA converges faster (avg {classical_stats.get('mean_generations', 0):.1f} vs {triadic_stats.get('mean_generations', 0):.1f} generations)")
    elif triadic_stats.get('mean_generations', float('inf')) < classical_stats.get('mean_generations', float('inf')):
        print(f"✓ Triadic GA converges faster (avg {triadic_stats.get('mean_generations', 0):.1f} vs {classical_stats.get('mean_generations', 0):.1f} generations)")
    else:
        print("= Both converge at similar speed")
    
    print("="*70 + "\n")

def main():
    print("="*70)
    print(" " * 15 + "CLASSICAL GA vs TRIADIC GA COMPARISON")
    print("="*70)
    
    # Run both algorithms
    classical_output = run_algorithm('classical_ga', 'classical_results.txt')
    if not classical_output:
        print("✗ Failed to run Classical GA")
        return
    
    triadic_output = run_algorithm('triadic_ga', 'triadic_results.txt')
    if not triadic_output:
        print("✗ Failed to run Triadic GA")
        return
    
    # Extract statistics
    classical_stats = extract_statistics(classical_output, "Classical")
    triadic_stats = extract_statistics(triadic_output, "Triadic")
    
    if not classical_stats:
        print("✗ Failed to extract Classical GA statistics")
        return
    
    if not triadic_stats:
        print("✗ Failed to extract Triadic GA statistics")
        return
    
    # Print comparison
    print_comparison(classical_stats, triadic_stats)

if __name__ == '__main__':
    main()
