use benchmark_common::{limit_menu_io, merge_best, pick_promoted_indices};
use rand::thread_rng;
use rand::Rng;
use std::collections::HashSet;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::t_enum::Degree;

use crate::jssp_problem::JSSPProblem;
use crate::peirce_triadic_jssp::{JSSPIndividual, PeirceTriadicJSSP, PoolCategory as JsspPool};
use crate::peirce_triadic_qap::{PeirceTriadicQAP, PoolCategory as QapPool, QAPIndividual};
use crate::peirce_triadic_tsp::{PeirceTriadicTSP, PoolCategory as TspPool, TSPIndividual};
use crate::qap_problem::QAPProblem;
use crate::tsp_problem::TSPProblem;

fn build_promoted_tsp(
    limit: &[TSPIndividual],
    true_percent: u8,
    problem: &TSPProblem,
    rng: &mut impl Rng,
) -> (Vec<TSPIndividual>, usize, usize) {
    let n = limit.len();
    if n == 0 {
        return (Vec::new(), 0, 0);
    }
    let (true_count, false_count) = benchmark_common::split_counts(n, true_percent);
    let picked = pick_promoted_indices(n, true_percent, rng);
    let set: HashSet<usize> = picked.into_iter().collect();
    let promoted = limit
        .iter()
        .enumerate()
        .filter_map(|(i, ind)| {
            if set.contains(&i) {
                let mut p = ind.clone();
                for d in p.route_degrees.iter_mut() {
                    *d = Triadic::new(Degree::T);
                }
                p.category = TspPool::True;
                p.evaluate_fitness(problem);
                Some(p)
            } else {
                None
            }
        })
        .collect();
    (promoted, true_count, false_count)
}

fn build_promoted_jssp(
    limit: &[JSSPIndividual],
    true_percent: u8,
    problem: &JSSPProblem,
    rng: &mut impl Rng,
) -> (Vec<JSSPIndividual>, usize, usize) {
    let n = limit.len();
    if n == 0 {
        return (Vec::new(), 0, 0);
    }
    let (true_count, false_count) = benchmark_common::split_counts(n, true_percent);
    let picked = pick_promoted_indices(n, true_percent, rng);
    let set: HashSet<usize> = picked.into_iter().collect();
    let promoted = limit
        .iter()
        .enumerate()
        .filter_map(|(i, ind)| {
            if set.contains(&i) {
                let mut p = ind.clone();
                for d in p.key_degrees.iter_mut() {
                    *d = Triadic::new(Degree::T);
                }
                p.category = JsspPool::True;
                p.evaluate_fitness(problem);
                Some(p)
            } else {
                None
            }
        })
        .collect();
    (promoted, true_count, false_count)
}

fn build_promoted_qap(
    limit: &[QAPIndividual],
    true_percent: u8,
    problem: &QAPProblem,
    rng: &mut impl Rng,
) -> (Vec<QAPIndividual>, usize, usize) {
    let n = limit.len();
    if n == 0 {
        return (Vec::new(), 0, 0);
    }
    let (true_count, false_count) = benchmark_common::split_counts(n, true_percent);
    let picked = pick_promoted_indices(n, true_percent, rng);
    let set: HashSet<usize> = picked.into_iter().collect();
    let promoted = limit
        .iter()
        .enumerate()
        .filter_map(|(i, ind)| {
            if set.contains(&i) {
                let mut p = ind.clone();
                for d in p.route_degrees.iter_mut() {
                    *d = Triadic::new(Degree::T);
                }
                p.category = QapPool::True;
                p.evaluate_fitness(problem);
                Some(p)
            } else {
                None
            }
        })
        .collect();
    (promoted, true_count, false_count)
}

fn print_limit_banner(limit_len: usize, total_across_runs: usize, phase1_best: f32) {
    println!("\n╔═══════════════════════════════════════════════════════════════════╗");
    println!(
        "║  LIMIT pool from final run: {} chromosomes (total across runs: {}) ║",
        limit_len, total_across_runs
    );
    println!("╚═══════════════════════════════════════════════════════════════════╝\n");
    println!("  Phase-1 TRUE-pool best: {:.6}\n", phase1_best);
}

pub fn maybe_run_tsp_limit_menu(ga: &mut PeirceTriadicTSP, total_limit_across_runs: usize) {
    if total_limit_across_runs == 0 {
        return;
    }

    let (phase1_best, limit_snapshot) = ga.phase1_snapshot();
    if limit_snapshot.is_empty() {
        return;
    }

    let true_n = ga.true_pool.individuals.len();
    let limit_n = ga.limit_pool.individuals.len();
    let false_n = ga.false_pool.individuals.len();
    print_limit_banner(limit_snapshot.len(), total_limit_across_runs, phase1_best);

    let choice = limit_menu_io::show_limit_menu_choice(true_n, limit_n, false_n);
    let mut rng = thread_rng();
    let problem = ga.problem.clone();

    match choice {
        1 => {
            println!("\n✓ Promoting ALL LIMIT → TRUE (phase-2 cohort only)...");
            let (promoted, to_true, to_false) =
                build_promoted_tsp(&limit_snapshot, 100, &problem, &mut rng);
            println!("  Promoted: {} | Discarded: {}", to_true, to_false);
            if !promoted.is_empty() {
                println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                let phase2_best = ga.run_phase2_promoted(promoted, &mut rng);
                let final_best = merge_best(phase1_best as f64, Some(phase2_best as f64));
                println!(
                    "\n✅ Phase-2 done. Phase-1: {:.6} | Phase-2: {:.6} | Final: {:.6}\n",
                    phase1_best, phase2_best, final_best
                );
            }
        }
        2 => {
            println!(
                "\n✓ Discarding all {} LIMIT chromosomes. Phase-1 best unchanged: {:.6}\n",
                limit_snapshot.len(),
                phase1_best
            );
        }
        3 => {
            let true_pct = limit_menu_io::get_limit_percentage_input();
            println!(
                "\n✓ Promoting {:.0}% LIMIT → TRUE, {:.0}% discarded...",
                true_pct,
                100.0 - true_pct
            );
            let (promoted, to_true, to_false) = build_promoted_tsp(
                &limit_snapshot,
                true_pct.round() as u8,
                &problem,
                &mut rng,
            );
            println!("  Promoted: {} | Discarded: {}", to_true, to_false);
            if !promoted.is_empty() {
                println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                let phase2_best = ga.run_phase2_promoted(promoted, &mut rng);
                let final_best = merge_best(phase1_best as f64, Some(phase2_best as f64));
                println!(
                    "\n✅ Phase-2 done. Phase-1: {:.6} | Phase-2: {:.6} | Final: {:.6}\n",
                    phase1_best, phase2_best, final_best
                );
            } else {
                println!("\n  No chromosomes promoted; phase-1 best unchanged.\n");
            }
        }
        4 => println!("\n👋 Exiting without LIMIT post-processing.\n"),
        _ => unreachable!(),
    }
    println!("✅ LIMIT menu processing complete.\n");
}

pub fn maybe_run_jssp_limit_menu(ga: &mut PeirceTriadicJSSP, total_limit_across_runs: usize) {
    if total_limit_across_runs == 0 {
        return;
    }

    let (phase1_best, limit_snapshot) = ga.phase1_snapshot();
    if limit_snapshot.is_empty() {
        return;
    }

    let true_n = ga.true_pool.individuals.len();
    let limit_n = ga.limit_pool.individuals.len();
    let false_n = ga.false_pool.individuals.len();
    print_limit_banner(limit_snapshot.len(), total_limit_across_runs, phase1_best);

    let choice = limit_menu_io::show_limit_menu_choice(true_n, limit_n, false_n);
    let mut rng = thread_rng();
    let problem = ga.problem.clone();

    match choice {
        1 => {
            println!("\n✓ Promoting ALL LIMIT → TRUE (phase-2 cohort only)...");
            let (promoted, to_true, to_false) =
                build_promoted_jssp(&limit_snapshot, 100, &problem, &mut rng);
            println!("  Promoted: {} | Discarded: {}", to_true, to_false);
            if !promoted.is_empty() {
                println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                let phase2_best = ga.run_phase2_promoted(promoted, &mut rng);
                let final_best = merge_best(phase1_best as f64, Some(phase2_best as f64));
                println!(
                    "\n✅ Phase-2 done. Phase-1: {:.6} | Phase-2: {:.6} | Final: {:.6}\n",
                    phase1_best, phase2_best, final_best
                );
            }
        }
        2 => {
            println!(
                "\n✓ Discarding all {} LIMIT chromosomes. Phase-1 best unchanged: {:.6}\n",
                limit_snapshot.len(),
                phase1_best
            );
        }
        3 => {
            let true_pct = limit_menu_io::get_limit_percentage_input();
            println!(
                "\n✓ Promoting {:.0}% LIMIT → TRUE, {:.0}% discarded...",
                true_pct,
                100.0 - true_pct
            );
            let (promoted, to_true, to_false) = build_promoted_jssp(
                &limit_snapshot,
                true_pct.round() as u8,
                &problem,
                &mut rng,
            );
            println!("  Promoted: {} | Discarded: {}", to_true, to_false);
            if !promoted.is_empty() {
                println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                let phase2_best = ga.run_phase2_promoted(promoted, &mut rng);
                let final_best = merge_best(phase1_best as f64, Some(phase2_best as f64));
                println!(
                    "\n✅ Phase-2 done. Phase-1: {:.6} | Phase-2: {:.6} | Final: {:.6}\n",
                    phase1_best, phase2_best, final_best
                );
            } else {
                println!("\n  No chromosomes promoted; phase-1 best unchanged.\n");
            }
        }
        4 => println!("\n👋 Exiting without LIMIT post-processing.\n"),
        _ => unreachable!(),
    }
    println!("✅ LIMIT menu processing complete.\n");
}

pub fn maybe_run_qap_limit_menu(ga: &mut PeirceTriadicQAP, total_limit_across_runs: usize) {
    if total_limit_across_runs == 0 {
        return;
    }

    let (phase1_best, limit_snapshot) = ga.phase1_snapshot();
    if limit_snapshot.is_empty() {
        return;
    }

    let true_n = ga.true_pool.individuals.len();
    let limit_n = ga.limit_pool.individuals.len();
    let false_n = ga.false_pool.individuals.len();
    print_limit_banner(limit_snapshot.len(), total_limit_across_runs, phase1_best);

    let choice = limit_menu_io::show_limit_menu_choice(true_n, limit_n, false_n);
    let mut rng = thread_rng();
    let problem = ga.problem.clone();

    match choice {
        1 => {
            println!("\n✓ Promoting ALL LIMIT → TRUE (phase-2 cohort only)...");
            let (promoted, to_true, to_false) =
                build_promoted_qap(&limit_snapshot, 100, &problem, &mut rng);
            println!("  Promoted: {} | Discarded: {}", to_true, to_false);
            if !promoted.is_empty() {
                println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                let phase2_best = ga.run_phase2_promoted(promoted, &mut rng);
                let final_best = merge_best(phase1_best as f64, Some(phase2_best as f64));
                println!(
                    "\n✅ Phase-2 done. Phase-1: {:.6} | Phase-2: {:.6} | Final: {:.6}\n",
                    phase1_best, phase2_best, final_best
                );
            }
        }
        2 => {
            println!(
                "\n✓ Discarding all {} LIMIT chromosomes. Phase-1 best unchanged: {:.6}\n",
                limit_snapshot.len(),
                phase1_best
            );
        }
        3 => {
            let true_pct = limit_menu_io::get_limit_percentage_input();
            println!(
                "\n✓ Promoting {:.0}% LIMIT → TRUE, {:.0}% discarded...",
                true_pct,
                100.0 - true_pct
            );
            let (promoted, to_true, to_false) = build_promoted_qap(
                &limit_snapshot,
                true_pct.round() as u8,
                &problem,
                &mut rng,
            );
            println!("  Promoted: {} | Discarded: {}", to_true, to_false);
            if !promoted.is_empty() {
                println!("\n🔄 Phase-2 evolution on promoted cohort only...\n");
                let phase2_best = ga.run_phase2_promoted(promoted, &mut rng);
                let final_best = merge_best(phase1_best as f64, Some(phase2_best as f64));
                println!(
                    "\n✅ Phase-2 done. Phase-1: {:.6} | Phase-2: {:.6} | Final: {:.6}\n",
                    phase1_best, phase2_best, final_best
                );
            } else {
                println!("\n  No chromosomes promoted; phase-1 best unchanged.\n");
            }
        }
        4 => println!("\n👋 Exiting without LIMIT post-processing.\n"),
        _ => unreachable!(),
    }
    println!("✅ LIMIT menu processing complete.\n");
}
