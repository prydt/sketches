use divan::black_box;
use uuid7::generate_uuid7;

#[divan::bench]
fn bench_uuid7() -> anyhow::Result<u128> {
    black_box(generate_uuid7())
}

fn main() {
    divan::main();
}
