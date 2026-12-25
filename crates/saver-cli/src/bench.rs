//! `motifsaver bench`: what each scene costs, shown in a preview window.

use crate::stats;
use anyhow::{Context, Result};
use saver_scenes::{cache_dir, find, SCENES};
use serde_json::{json, Value};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const SETTLE: Duration = Duration::from_secs(3);
const MEASURE: u32 = 5;

/// The last results, if there are any.
pub fn saved() -> Value {
    cache_dir()
        .and_then(|dir| std::fs::read(dir.join("bench.json")).ok())
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or(Value::Null)
}

fn measure(scene: &str) -> Result<Option<Value>> {
    let view = std::env::current_exe()?.with_file_name("motifsaver-view");
    let mut child = Command::new(view)
        .args(["--scene", scene, "--window"])
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .context("starting motifsaver-view")?;
    let id = child.id();
    std::thread::sleep(SETTLE);
    let tree = || stats::trees(|p| p.pid == id);
    let ticks = |all: &[stats::Process]| all.iter().map(|p| p.ticks).sum::<u64>();
    let (before, started) = (ticks(&tree()), Instant::now());
    let (mut busy, mut vram) = (0.0, 0.0f32);
    for _ in 0..MEASURE {
        std::thread::sleep(Duration::from_secs(1));
        let (cards, all) = (stats::gpu(), tree());
        let used = all.iter().filter_map(|p| cards.get(&p.pid));
        let (now_busy, now_vram) = used.fold((0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
        busy += now_busy;
        vram = vram.max(now_vram);
    }
    let all = tree();
    let seconds = started.elapsed().as_secs_f32();
    let cpu = ticks(&all).saturating_sub(before) as f32 / seconds;
    let memory: u64 = all.iter().map(|p| p.memory).sum();
    let running = matches!(child.try_wait(), Ok(None));
    let _ = Command::new("kill").args(["-TERM", "--", &format!("-{id}")]).status();
    let _ = child.wait();
    Ok(running.then(|| {
        json!({ "scene": scene, "cpu": cpu.round(), "memory": memory / (1 << 20),
            "gpu": (busy / MEASURE as f32).round(), "vram": vram })
    }))
}

pub fn run(names: &[&str]) -> Result<()> {
    for name in names {
        anyhow::ensure!(saver_scenes::is_name(name), "there is no scene '{name}'");
    }
    let chosen: Vec<&str> = match names {
        [] => SCENES.iter().map(|s| s.name).collect(),
        names => names.to_vec(),
    };
    println!("Leave the small windows open; {} s a scene.", SETTLE.as_secs() as u32 + MEASURE);
    println!("{:<28} {:>6} {:>9} {:>6} {:>9}", "scene", "CPU", "memory", "GPU", "GPU mem");
    let mut results = Vec::new();
    for name in chosen {
        let title = find(name).map_or(name, |s| s.name);
        let Some(row) = measure(name)? else {
            println!("{title:<28} closed before it could be measured");
            continue;
        };
        println!(
            "{title:<28} {:>5}% {:>6} MB {:>5}% {:>6} MB",
            row["cpu"], row["memory"], row["gpu"], row["vram"]
        );
        results.push(row);
        if let Some(dir) = cache_dir() {
            std::fs::create_dir_all(&dir)?;
            std::fs::write(dir.join("bench.json"), Value::from(results.clone()).to_string())?;
        }
    }
    println!("CPU is a share of one core; GPU columns need an NVIDIA card.");
    Ok(())
}
