// use criterion::{Criterion, black_box, criterion_group, criterion_main};
// // mod crate::trace_code;
// use trace_code::TraceCode;

// fn bench_one_id(c: &mut Criterion) {
//     let mut tc = TraceCode::new();
//     c.bench_function("one_id", |b| {
//         b.iter(|| {
//             let _ = tc.one_id(1234);
//         })
//     });
// }

// fn bench_some_id_100(c: &mut Criterion) {
//     let mut tc = TraceCode::new();
//     c.bench_function("some_id_100", |b| {
//         b.iter(|| {
//             let _ = tc.some_id(1234, 100);
//         })
//     });
// }

// criterion_group!(benches, bench_one_id, bench_some_id_100);
// criterion_main!(benches);
