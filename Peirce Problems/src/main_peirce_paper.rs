mod peirce_ga_paper_tsp;
mod tsp_problem;
mod dataset;
mod visualization_paper_tsp;
mod tsp_paper_suite;

fn main() {
    tsp_paper_suite::run_all_modes(
        "triadic_peirce_tsp_paper",
        "Triadic Peircean GA TSP (Paper Ops)",
    );
}
