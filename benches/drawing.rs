#[macro_use]
extern crate criterion;

use criterion::{black_box, Criterion};
use gol::rendering::Render;

fn criterion_benchmark(c: &mut Criterion) {
    let mut world = gol::world::World::new();
    world.some_alive();
    let mut buffer = vec![0; (gol::WIDTH * gol::HEIGHT) as usize];

    c.bench_function("draw frame", |b| {
        b.iter(|| {
            world.draw(black_box(&mut buffer));
        })
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
