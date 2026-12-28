//! Spec 0006, 3a.6 M2, spike C: the mesher's own time a region for every benchmark case,
//! from a region's sampled volume to a `Surface`, without the copy into Bevy's mesh.
use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use mesh_cases::Case;
use surface::Surface;

fn surface(c: &mut Criterion) {
    let mut group = c.benchmark_group("surface");
    for case in Case::ALL {
        let regions = case.regions();
        group.throughput(Throughput::Elements(
            u64::try_from(regions.len()).unwrap_or(u64::MAX),
        ));
        group.bench_function(case.name(), |b| {
            b.iter(|| {
                for volume in &regions {
                    black_box(Surface::of(black_box(volume)));
                }
            });
        });
    }
    group.finish();
}

criterion_group!(benches, surface);
criterion_main!(benches);
