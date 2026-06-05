pub mod jssp_la21;
pub mod limit_menu_io;
pub mod plots;

use rand::seq::SliceRandom;
use rand::Rng;
use std::sync::OnceLock;


pub fn is_fast_mode() -> bool {
    static FAST: OnceLock<bool> = OnceLock::new();
    *FAST.get_or_init(|| {
        std::env::var("GA_FAST")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true") || v.eq_ignore_ascii_case("yes"))
            .unwrap_or(false)
    })
}

fn env_usize(key: &str, default: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(default)
}

pub fn paper_runs(paper_default: usize) -> usize {
    if is_fast_mode() {
        env_usize("GA_RUNS", 3)
    } else {
        env_usize("GA_RUNS", paper_default)
    }
}

pub fn paper_max_generations(paper_default: usize) -> usize {
    if is_fast_mode() {
        let cap = match paper_default {
            n if n >= 50_000 => 8_000,
            n if n >= 2_000 => 600,
            _ => 400,
        };
        env_usize("GA_MAX_GEN", cap)
    } else {
        env_usize("GA_MAX_GEN", paper_default)
    }
}

pub fn paper_stagnation_limit(paper_default: usize) -> usize {
    if is_fast_mode() {
        let cap = match paper_default {
            n if n >= 5_000 => 2_000,
            _ => 100,
        };
        env_usize("GA_STAG", cap)
    } else {
        env_usize("GA_STAG", paper_default)
    }
}

pub fn print_paper_config(runs: usize, max_gen: usize, stag: usize) {
    if is_fast_mode() {
        println!(
            "  [GA_FAST] runs={} max_gen={} stagnation={} (set GA_FAST=0 for full paper settings)",
            runs, max_gen, stag
        );
    }
}


pub fn modes_for_run() -> Vec<LimitRunMode> {
    if let Ok(raw) = std::env::var("GA_MODES") {
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("all") {
            return LimitRunMode::ALL.to_vec();
        }
        if trimmed.eq_ignore_ascii_case("report") {
            return LimitRunMode::REPORT.to_vec();
        }
        let mut modes = Vec::new();
        for part in trimmed.split(',') {
            if let Some(m) = LimitRunMode::from_slug(part) {
                if !modes.contains(&m) {
                    modes.push(m);
                }
            }
        }
        if !modes.is_empty() {
            return modes;
        }
    }
    LimitRunMode::REPORT.to_vec()
}

pub fn print_modes_banner(modes: &[LimitRunMode]) {
    let names: Vec<&str> = modes.iter().map(|m| m.slug()).collect();
    println!(
        "  [GA_MODES] Running {} mode(s): {} (GA_MODES=all for full suite)",
        modes.len(),
        names.join(", ")
    );
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LimitRunMode {
    Baseline,
    Split50_50,
    Split80_20,
    AllFalse,
    AllTrue,
}

impl LimitRunMode {
    pub const ALL: [LimitRunMode; 5] = [
        LimitRunMode::Baseline,
        LimitRunMode::Split50_50,
        LimitRunMode::Split80_20,
        LimitRunMode::AllFalse,
        LimitRunMode::AllTrue,
    ];


    pub const REPORT: [LimitRunMode; 2] = [
        LimitRunMode::Split50_50,
        LimitRunMode::Split80_20,
    ];

    pub fn from_slug(slug: &str) -> Option<LimitRunMode> {
        match slug.trim().to_lowercase().as_str() {
            "baseline" => Some(LimitRunMode::Baseline),
            "limit50" | "50" | "50-50" | "5050" => Some(LimitRunMode::Split50_50),
            "limit80" | "80" | "80-20" | "8020" => Some(LimitRunMode::Split80_20),
            "limit100false" | "100false" | "allfalse" => Some(LimitRunMode::AllFalse),
            "limit100true" | "100true" | "alltrue" => Some(LimitRunMode::AllTrue),
            _ => None,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            LimitRunMode::Baseline => "baseline",
            LimitRunMode::Split50_50 => "limit50",
            LimitRunMode::Split80_20 => "limit80",
            LimitRunMode::AllFalse => "limit100false",
            LimitRunMode::AllTrue => "limit100true",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            LimitRunMode::Baseline => "Baseline (no LIMIT phase)",
            LimitRunMode::Split50_50 => "LIMIT 50% TRUE / 50% FALSE",
            LimitRunMode::Split80_20 => "LIMIT 80% TRUE / 20% FALSE",
            LimitRunMode::AllFalse => "LIMIT 100% FALSE (discard)",
            LimitRunMode::AllTrue => "LIMIT 100% TRUE",
        }
    }

    pub fn true_percent(self) -> Option<u8> {
        match self {
            LimitRunMode::Baseline | LimitRunMode::AllFalse => None,
            LimitRunMode::Split50_50 => Some(50),
            LimitRunMode::Split80_20 => Some(80),
            LimitRunMode::AllTrue => Some(100),
        }
    }

    pub fn runs_phase2(self) -> bool {
        matches!(
            self,
            LimitRunMode::Split50_50 | LimitRunMode::Split80_20 | LimitRunMode::AllTrue
        )
    }
}

pub fn split_counts(n: usize, true_percent: u8) -> (usize, usize) {
    if n == 0 {
        return (0, 0);
    }
    let true_count = ((n as f32) * (true_percent as f32 / 100.0)).round() as usize;
    let true_count = true_count.min(n);
    (true_count, n - true_count)
}

pub fn pick_promoted_indices(n: usize, true_percent: u8, rng: &mut impl Rng) -> Vec<usize> {
    let (true_count, _) = split_counts(n, true_percent);
    let mut indices: Vec<usize> = (0..n).collect();
    indices.shuffle(rng);
    indices[..true_count].to_vec()
}

pub fn phase2_generations(max_generations: usize) -> usize {
    (max_generations / 2).max(50)
}

pub fn track_gen_to_optimal(
    best: f64,
    optimal: f64,
    eps: f64,
    gen: usize,
    current: &mut Option<usize>,
) {
    if current.is_none() && best <= optimal + eps {
        *current = Some(gen);
    }
}

pub fn merge_best(phase1_best: f64, phase2_best: Option<f64>) -> f64 {
    phase2_best
        .map(|p2| phase1_best.min(p2))
        .unwrap_or(phase1_best)
}

pub fn print_mode_summary(mode: LimitRunMode, optimal: f64, bests: &[f64]) {
    let n = bests.len().max(1) as f64;
    let min = bests.iter().cloned().fold(f64::INFINITY, f64::min);
    let max = bests.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let mean = bests.iter().sum::<f64>() / n;
    let std = (bests.iter().map(|b| (b - mean).powi(2)).sum::<f64>() / n).sqrt();
    println!("\n--- {} ---", mode.title());
    println!("  Optimal: {:.2}", optimal);
    println!("  Best:    {:.2}", min);
    println!("  Worst:   {:.2}", max);
    println!("  Mean:    {:.2}", mean);
    println!("  Std:     {:.2}", std);
}


pub fn scan_gen_to_optimal(history: &[f64], optimal: f64, eps: f64) -> Option<usize> {
    let threshold = optimal + eps;
    history
        .iter()
        .enumerate()
        .find(|&(_, &v)| v <= threshold)
        .map(|(gen, _)| gen)
}


pub fn generations_executed(history: &[f64]) -> usize {
    history.len().saturating_sub(1)
}


pub fn print_convergence_speed_summary(
    optimal: f64,
    eps: f64,
    gens_to_opt: &[Option<usize>],
    gens_executed: &[usize],
    paper_max_generations: usize,
    paper_note: &str,
) {
    let n = gens_to_opt.len().max(1);
    let reached: Vec<usize> = gens_to_opt.iter().filter_map(|&g| g).collect();
    let threshold = optimal + eps;

    println!("\n  Time to ε-optimal (ε={:.1}, first gen with best ≤ {:.2}):", eps, threshold);
    if reached.is_empty() {
        println!("    No run reached ε-optimal within recorded history.");
    } else {
        let min = *reached.iter().min().unwrap();
        let max = *reached.iter().max().unwrap();
        let mean = reached.iter().sum::<usize>() as f64 / reached.len() as f64;
        println!(
            "    Runs hit ε-opt: {}/{} ({:.0}%)",
            reached.len(),
            n,
            100.0 * reached.len() as f64 / n as f64
        );
        println!(
            "    Gen@ε-opt — Best: {} | Worst: {} | Mean: {:.1}",
            min, max, mean
        );
    }

    if !gens_executed.is_empty() {
        let mean_g = gens_executed.iter().sum::<usize>() as f64 / gens_executed.len() as f64;
        let min_g = *gens_executed.iter().min().unwrap();
        let max_g = *gens_executed.iter().max().unwrap();
        println!(
            "    Generations executed — Best: {} | Worst: {} | Mean: {:.1}",
            min_g, max_g, mean_g
        );
    }

    println!(
        "    Paper experiment budget: {} generations ({})",
        paper_max_generations, paper_note
    );
    if !reached.is_empty() {
        let mean_opt = reached.iter().sum::<usize>() as f64 / reached.len() as f64;
        if mean_opt < paper_max_generations as f64 {
            println!(
                "    → On average, ε-optimal reached {:.0}% through the paper's generation budget.",
                100.0 * mean_opt / paper_max_generations as f64
            );
        }
    }
}
