use criterion::{Criterion, criterion_group, criterion_main};
use std::{
    hint::black_box,
    time::{SystemTime, UNIX_EPOCH},
};
use trace_code::trace_code::TraceCode;

fn bench_one_id(c: &mut Criterion) {
    c.bench_function("one_id", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let id = tc.one_id(1234);
            black_box(id);
        })
    });
}

fn bench_some_id_100(c: &mut Criterion) {
    c.bench_function("some_id_100", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let ids = tc.some_id(1234, 100);
            black_box(ids);
        })
    });
}

fn bench_valid_true(c: &mut Criterion) {
    c.bench_function("bench_valid_true", |b| {
        b.iter(|| {
            let tc = TraceCode::new();
            let flag = tc.valid("31117730199660159518");
            black_box(flag);
        })
    });
}

fn bench_valid_false(c: &mut Criterion) {
    c.bench_function("bench_valid_false", |b| {
        b.iter(|| {
            let tc = TraceCode::new();
            let flag = tc.valid("41117730199660159518");
            black_box(flag);
        })
    });
}

fn bench_dump_10(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_dump_10");
    group.sample_size(1000);
    group.bench_function("bench_dump_10", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_10",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 10, file_name);
        })
    });

    group.bench_function("bench_dump_async_10", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_10",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 10, file_name);
        })
    });
    group.finish();
}

fn bench_dump_10_000(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_dump_10_000");
    group.sample_size(700);
    group.bench_function("bench_dump_1万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_1万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 10_000, file_name);
        })
    });

    group.bench_function("bench_dump_async_1万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_1万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 10_000, file_name);
        })
    });
    group.finish();
}

fn bench_dump_100_000(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_dump_100_000");
    group.sample_size(50);
    group.bench_function("bench_dump_10万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_10万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 100_000, file_name);
        })
    });
    group.bench_function("bench_dump_async_10万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_10万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 100_000, file_name);
        })
    });
    group.finish();
}

fn bench_dump_500_000(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_dump_500_000");
    group.sample_size(65);
    group.bench_function("bench_dump_50万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_50万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 500_000, file_name);
        })
    });

    group.bench_function("bench_dump_async_50万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_50万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 500_000, file_name);
        })
    });
    group.finish();
}

fn bench_dump_1_000_000(c: &mut Criterion) {
    let mut group = c.benchmark_group("bench_dump_1_000_000");
    group.sample_size(20);
    group.bench_function("bench_dump_100万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_100万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 1_000_000, file_name);
        })
    });
    group.bench_function("bench_dump_async_100万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_100万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 1_000_000, file_name);
        })
    });
    group.finish();
}

fn bench_dump_5_000_000(c: &mut Criterion) {
    c.bench_function("bench_dump_500万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_500万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 5_000_000, file_name);
        })
    });

    c.bench_function("bench_dump_async_500万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_500万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 5_000_000, file_name);
        })
    });
}

fn bench_dump_10_000_000(c: &mut Criterion) {
    c.bench_function("bench_dump_1000万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_1000万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 10_000_000, file_name);
        })
    });

    c.bench_function("bench_dump_async_1000万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_1000万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 10_000_000, file_name);
        })
    });
}

fn bench_dump_50_000_000(c: &mut Criterion) {
    c.bench_function("bench_dump_5000万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_5000万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 50_000_000, file_name);
        })
    });

    c.bench_function("bench_dump_async_5000万", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_5000万",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 50_000_000, file_name);
        })
    });
}

fn bench_dump_100_000_000(c: &mut Criterion) {
    c.bench_function("bench_dump_1亿", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_1亿",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump(1234, 100_000_000, file_name);
        })
    });

    c.bench_function("bench_dump_async_1亿", |b| {
        b.iter(|| {
            let mut tc = TraceCode::new();
            let file_name = format!(
                "C:/Users/paul/Desktop/1500DT_230614/trace_code_{}_{}.txt",
                "bench_dump_async_1亿",
                SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()
            );
            tc.dump_async(1234, 100_000_000, file_name);
        })
    });
}

criterion_group!(bench_base, bench_one_id, bench_some_id_100, bench_valid_true, bench_valid_false);

criterion_group!(
    bench_dump,
    bench_dump_10,
    // bench_dump_10_000,
    // bench_dump_100_000,
    // bench_dump_500_000,
    // bench_dump_1_000_000,
    // bench_dump_5_000_000,
    // bench_dump_10_000_000,
    // bench_dump_50_000_000,
    // bench_dump_100_000_000,
);

criterion_main!(bench_dump);
