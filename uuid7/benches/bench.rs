use divan::black_box;
use uuid7::generate_uuid7;

#[divan::bench]
fn bench_uuid7() -> Result<u128, String> {
    black_box(generate_uuid7())
}

fn main() {
    divan::main();
}
