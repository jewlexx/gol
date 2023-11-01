#[macro_use]
extern crate criterion;

use std::collections::HashSet;

use criterion::{black_box, Criterion};
use gol::{rendering::Render, vector::Vec2};

fn criterion_benchmark(c: &mut Criterion) {
    let mut world = gol::world::World::new();
    world.some_alive();
    let mut buffer = vec![0; (gol::WIDTH * gol::HEIGHT) as usize];

    c.bench_function("draw frame", |b| {
        b.iter(|| {
            world.draw(black_box(&mut buffer));
        })
    });

    c.bench_function("count dead neighbours", |b| {
        b.iter(|| {
            let center = black_box(Vec2::new(9, 9));

            let mut set = HashSet::<Vec2>::new();

            for neighbour in center.neighbours() {
                set.insert(black_box(neighbour));
                for neighbour in neighbour.neighbours() {
                    set.insert(black_box(neighbour));
                    for neighbour in neighbour.neighbours() {
                        set.insert(black_box(neighbour));
                    }
                }
            }
        });
    });
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
