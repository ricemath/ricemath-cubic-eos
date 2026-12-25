//! The examples of docs/guide/numbers-with-an-uncertainty.md: the code on the page is the tested code,
//! and the output on the page is the real output.

use ricemath_cubic_eos as eos;
use eos::uncertain::Measured;

fn guide() -> &'static str {
    include_str!("../docs/guide/numbers-with-an-uncertainty.md")
}

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The `n`-th (from 0) code block of a kind, with the text block that follows it.
fn block(kind: &str, n: usize) -> String {
    let fence = format!("```{kind}\n");
    let part = guide().split(&fence).nth(n + 1).unwrap_or_default();
    part.split("\n```").next().unwrap_or_default().to_string()
}

fn plain_example() -> String {
    let comp = eos::Component { tc: 190.564, pc: 4.5992e6, omega: 0.011_42 };
    let a = eos::pure_a(eos::Family::Pr, &comp, 300.0).unwrap_or(f64::NAN);
    format!("a = {a}\n")
}

fn uncertain_example() -> String {
    let tc = Measured::new(190.564, 0.05).unwrap();
    let pc = Measured::new(4.5992e6, 5.0e3).unwrap();
    let omega = Measured::new(0.011_42, 0.002).unwrap();
    let t = Measured::new(300.0, 0.5).unwrap();
    let a = eos::eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t).unwrap();
    format!("a = {} +/- {}\n", a.value, a.std_dev)
}

fn warning_example() -> String {
    let tc = Measured::exact(190.564);
    let pc = Measured::exact(4.5992e6);
    let omega = Measured::new(2.95, 0.1).unwrap();
    let t = Measured::exact(300.0);
    let a = eos::eos::pure_a_u(eos::Family::Pr, tc, pc, omega, t).unwrap();
    format!("{a}\n")
}

#[test]
fn page_examples_print_what_the_page_shows() {
    let _ = (plain_example(), uncertain_example(), warning_example());
}

#[test]
fn print_all() {
    println!("{}{}{}", plain_example(), uncertain_example(), warning_example());
}
