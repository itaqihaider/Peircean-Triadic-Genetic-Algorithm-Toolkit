use triadic_rust::data_types::t_i32::TI32;
use triadic_rust::data_types::triadic::Triadic;
use triadic_rust::data_types::triadic_type::Ttypes;
use triadic_rust::operators::triadic_op::{
    TriadicArithmeticOp, TriadicLogicalOp, TriadicRelationalOp,
};
use triadic_rust::prelude::*;
use triadic_rust::t_enum::Degree;
use triadic_rust::t_enum::Degree::{F, L, T};

fn degree_name(degree: Degree) -> &'static str {
    match degree {
        T => "T",
        F => "F",
        L => "L",
    }
}

fn tri_i32(value: i32, degree: Degree) -> TI32 {
    TI32::new(value, Triadic::new(degree))
}

fn print_var(name: &str, value: TI32) {
    println!(
        "{} = {}/{}",
        name,
        value.get_value(),
        degree_name(value.get_degree().get_value())
    );
}

fn print_degree(label: &str, degree: Triadic) {
    println!("{} = {}", label, degree_name(degree.get_value()));
}

fn print_result(label: &str, value: TI32) {
    println!(
        "{} = {}/{}",
        label,
        value.get_value(),
        degree_name(value.get_degree().get_value())
    );
}

fn main() {
    println!("=== Polished Tri<T> API Demo ===");
    let x = tri!(10);
    let y = tri!(5, T);
    let z = tri!(3, F);
    let sum = x.clone() + y.clone();
    let strict_sum = y.clone() + z.clone();
    let relation = y.tgt_1(&x);
    let mut status = tri!("pending");

    println!("x = {}", x);
    println!("y = {}", y);
    println!("z = {}", z);
    println!("x + y = {}", sum);
    println!("y + z = {}", strict_sum);
    println!("y > x = {}", relation);
    println!("x NOT_1 degree = {}", x.tnot_1());
    println!("status before update = {}", status);
    status.change_degree(T);
    println!("status after change_degree(T) = {}", status);
    status.change_degree(L);
    println!("status after change_degree(L) = {}", status);
    status.change_degree(F);
    println!("status after change_degree(F) = {}", status);
    println!("status truth_value = {:?}", status.truth_value());
    println!("status is_true = {}", status.is_true());
    println!("status require_true = {:?}", status.require_true());

    let mut score = tri!(85);
    score.resolve_with(|value| *value >= 50);
    println!("score after resolve_with(value >= 50) = {}", score);

    println!("=== Triadic Variable Demo ===");
    let a = tri_i32(10, T);
    let b = tri_i32(5, T);
    let c = tri_i32(3, L);
    let d = tri_i32(2, F);

    print_var("a", a);
    print_var("b", b);
    print_var("c", c);
    print_var("d", d);

    println!("\n=== Arithmetic Operators ===");
    print_result("a.tplus_1(b)", a.tplus_1(b));
    print_result("a.tsub_1(b)", a.tsub_1(b));
    print_result("a.tmul_1(b)", a.tmul_1(b));
    print_result("a.tdiv_1(b)", a.tdiv_1(b));
    print_result("a.tmod_1(b)", a.tmod_1(b));
    print_result("a.tplus_1(c)", a.tplus_1(c));
    print_result("a.tplus_1(d)", a.tplus_1(d));
    print_result("a.tplus(c)", a.tplus(c));

    println!("\n=== Relational Operators ===");
    print_result("b.tlt_1(a)", b.tlt_1(a));
    print_result("a.tgt_1(b)", a.tgt_1(b));
    print_result("a.teq_1(b)", a.teq_1(b));
    print_result("a.tneq_1(b)", a.tneq_1(b));
    print_result("a.tlt_1(c)", a.tlt_1(c));

    println!("\n=== Logical AND Operators ===");
    print_degree("T tand_1 L", tri_i32(1, T).tand_1(tri_i32(1, L)));
    print_degree("T tand_2 L", tri_i32(1, T).tand_2(tri_i32(1, L)));
    print_degree("T tand_3 L", tri_i32(1, T).tand_3(tri_i32(1, L)));
    print_degree("T tand L", tri_i32(1, T).tand(tri_i32(1, L)));
    print_degree("L tand_1 F", tri_i32(1, L).tand_1(tri_i32(1, F)));
    print_degree("F tand_1 T", tri_i32(1, F).tand_1(tri_i32(1, T)));

    println!("\n=== Logical OR Operators ===");
    print_degree("T tor_1 L", tri_i32(1, T).tor_1(tri_i32(1, L)));
    print_degree("T tor_2 L", tri_i32(1, T).tor_2(tri_i32(1, L)));
    print_degree("T tor_3 L", tri_i32(1, T).tor_3(tri_i32(1, L)));
    print_degree("T tor L", tri_i32(1, T).tor(tri_i32(1, L)));
    print_degree("L tor_1 F", tri_i32(1, L).tor_1(tri_i32(1, F)));
    print_degree("F tor_1 T", tri_i32(1, F).tor_1(tri_i32(1, T)));

    println!("\n=== Logical NOT Operators ===");
    print_degree("T tnot_1", tri_i32(1, T).tnot_1());
    print_degree("L tnot_1", tri_i32(1, L).tnot_1());
    print_degree("F tnot_1", tri_i32(1, F).tnot_1());
    print_degree("T tnot_2", tri_i32(1, T).tnot_2());
    print_degree("L tnot_2", tri_i32(1, L).tnot_2());
    print_degree("F tnot_2", tri_i32(1, F).tnot_2());
    print_degree("T tnot_3", tri_i32(1, T).tnot_3());
    print_degree("L tnot_3", tri_i32(1, L).tnot_3());
    print_degree("F tnot_3", tri_i32(1, F).tnot_3());
    print_degree("T tnot_4", tri_i32(1, T).tnot_4());
    print_degree("L tnot_4", tri_i32(1, L).tnot_4());
    print_degree("F tnot_4", tri_i32(1, F).tnot_4());
}
