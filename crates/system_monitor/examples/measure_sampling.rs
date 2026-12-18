//! Prints how long sampling takes:
//! `cargo run --release -p system_monitor --example measure_sampling`

use std::time::{Duration, Instant};

use system_monitor::{AppDirectory, MonitorError, SystemSampler};

const GIGABYTE: f64 = 1_073_741_824.0;

fn main() -> Result<(), MonitorError> {
    let mut directory = AppDirectory::default();
    let started = Instant::now();
    let mut sampler = SystemSampler::new()?;
    println!("open: {:?}", started.elapsed());

    let started = Instant::now();
    sampler.resume()?;
    println!("resume: {:?}", started.elapsed());

    for _ in 0..5 {
        std::thread::sleep(Duration::from_millis(500));
        let started = Instant::now();
        let mut sample = sampler.sample(&mut directory)?;
        let elapsed = started.elapsed();
        sample
            .apps
            .sort_by_key(|app| std::cmp::Reverse(app.memory_bytes));
        println!(
            "sample: {elapsed:?}, {} apps, CPU {:.1}%, GPU {:.1}%, memory {:.1}/{:.1} GB, disk {:.0} B/s, network {:.0} bit/s, per-app network: {}",
            sample.apps.len(),
            sample.system.processor_percent,
            sample.system.graphics_percent,
            sample.system.memory.used_bytes as f64 / GIGABYTE,
            sample.system.memory.total_bytes as f64 / GIGABYTE,
            sample.system.disk_bytes_per_second,
            sample.system.network_bits_per_second,
            sample.has_app_network_usage,
        );
        for app in sample.apps.iter().take(4) {
            println!(
                "    {} ({}) {:.1}% {} MB",
                app.name,
                app.processes.len(),
                app.processor_percent,
                app.memory_bytes / 1_048_576
            );
        }
    }
    Ok(())
}
