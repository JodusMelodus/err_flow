use dyn_err::add;

fn main() {
    let a = 3;
    let b = 9;
    let c = add(a, b);
    println!("a + b = {c}");
}
