use divan::Bencher;
use k_way_merge::k_way_merge;

fn main() {
    divan::main();
}

/// Generate k sorted vectors with a total of n elements
fn generate_sorted_vecs(k: usize, total_elements: usize) -> Vec<Vec<i32>> {
    let elements_per_vec = total_elements / k;
    let mut vecs = Vec::with_capacity(k);

    for i in 0..k {
        let start = (i * elements_per_vec) as i32;
        let end = start + elements_per_vec as i32;
        vecs.push((start..end).collect());
    }

    vecs
}

#[divan::bench(args = [2, 4, 8, 16, 32])]
fn k_way_merge_1k_elements(bencher: Bencher, k: usize) {
    let vecs = generate_sorted_vecs(k, 1000);
    bencher.bench(|| {
        k_way_merge(vecs.clone()).collect::<Vec<_>>()
    });
}

#[divan::bench(args = [2, 4, 8, 16, 32])]
fn stdlib_sort_1k_elements(bencher: Bencher, k: usize) {
    let vecs = generate_sorted_vecs(k, 1000);
    bencher.bench(|| {
        let mut all: Vec<_> = vecs.iter().flatten().copied().collect();
        all.sort();
        all
    });
}

#[divan::bench(args = [2, 4, 8, 16, 32])]
fn k_way_merge_10k_elements(bencher: Bencher, k: usize) {
    let vecs = generate_sorted_vecs(k, 10_000);
    bencher.bench(|| {
        k_way_merge(vecs.clone()).collect::<Vec<_>>()
    });
}

#[divan::bench(args = [2, 4, 8, 16, 32])]
fn stdlib_sort_10k_elements(bencher: Bencher, k: usize) {
    let vecs = generate_sorted_vecs(k, 10_000);
    bencher.bench(|| {
        let mut all: Vec<_> = vecs.iter().flatten().copied().collect();
        all.sort();
        all
    });
}

#[divan::bench(args = [2, 4, 8, 16, 32])]
fn k_way_merge_100k_elements(bencher: Bencher, k: usize) {
    let vecs = generate_sorted_vecs(k, 100_000);
    bencher.bench(|| {
        k_way_merge(vecs.clone()).collect::<Vec<_>>()
    });
}

#[divan::bench(args = [2, 4, 8, 16, 32])]
fn stdlib_sort_100k_elements(bencher: Bencher, k: usize) {
    let vecs = generate_sorted_vecs(k, 100_000);
    bencher.bench(|| {
        let mut all: Vec<_> = vecs.iter().flatten().copied().collect();
        all.sort();
        all
    });
}
