//! Spec 0006, 3a.6 M2: the mesher's time a region for every benchmark case, from a region's
//! sampled volume to a Bevy mesh. The same file on both branches of the mesher spike.
use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};
use mesh_cases::Case;

fn terrain_mesh(c: &mut Criterion) {
    let mut group = c.benchmark_group("terrain_mesh");
    for case in Case::ALL {
        let regions = case.regions();
        group.throughput(Throughput::Elements(
            u64::try_from(regions.len()).unwrap_or(u64::MAX),
        ));
        group.bench_function(case.name(), |b| {
            b.iter(|| {
                let mut looks = bevy_client::LookValues::default();
                for volume in &regions {
                    black_box(bevy_client::terrain_mesh(black_box(volume), &mut looks));
                }
            });
        });
    }
    group.finish();
}

criterion_group!(benches, terrain_mesh);
criterion_main!(benches);
