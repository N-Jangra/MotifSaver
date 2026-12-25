//! What MotifSaver is using, and which XScreenSaver packages are whole.

use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

pub struct Process {
    pub pid: u32,
    pub name: String,
    /// Processor time used, in hundredths of a second.
    pub ticks: u64,
    /// Memory in bytes, with shared pages divided fairly.
    pub memory: u64,
}

fn read(pid: u32) -> Option<(u32, Process)> {
    let file = |name: &str| std::fs::read_to_string(format!("/proc/{pid}/{name}")).ok();
    let stat = file("stat")?;
    // The name is in brackets and may itself hold spaces.
    let (start, rest) = stat.rsplit_once(')')?;
    let name = start.split_once('(')?.1.to_string();
    let fields: Vec<&str> = rest.split_whitespace().collect();
    let parent = fields.get(1)?.parse().ok()?;
    let ticks = fields.get(11)?.parse::<u64>().ok()? + fields.get(12)?.parse::<u64>().ok()?;
    let memory = file("smaps_rollup")
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("Pss:")?.split_whitespace().next()?.parse::<u64>().ok()))
        .unwrap_or(0);
    Some((parent, Process { pid, name, ticks, memory: memory * 1024 }))
}

/// The settings window is a browser we open, but its cost is not the
/// screensaver's.
fn browser(name: &str) -> bool {
    ["chrome", "chromium", "brave", "msedge", "firefox", "xdg-open"]
        .iter()
        .any(|known| name.starts_with(known))
}

/// Every process that `wanted` picks, and whatever those started.
pub fn trees(wanted: impl Fn(&Process) -> bool) -> Vec<Process> {
    let mut all: BTreeMap<u32, (u32, Process)> = std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .filter_map(|pid| Some((pid, read(pid)?)))
        .collect();
    let mut chosen: Vec<u32> = all.values().filter(|(_, p)| wanted(p)).map(|(_, p)| p.pid).collect();
    let mut at = 0;
    while at < chosen.len() {
        let parent = chosen[at];
        let children = all
            .values()
            .filter(|(p, c)| *p == parent && !chosen.contains(&c.pid) && !browser(&c.name));
        let children: Vec<u32> = children.map(|(_, c)| c.pid).collect();
        chosen.extend(children);
        at += 1;
    }
    chosen.iter().filter_map(|pid| all.remove(pid).map(|(_, p)| p)).collect()
}

/// GPU busy percent and memory in MiB for each process, on NVIDIA cards.
pub fn gpu() -> BTreeMap<u32, (f32, f32)> {
    let out = Command::new("nvidia-smi").args(["pmon", "-c", "1", "-s", "um"]).output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    // gpu pid type sm mem enc dec jpg ofa fb ccpm command
    text.lines()
        .filter_map(|line| {
            let c: Vec<&str> = line.split_whitespace().collect();
            let number = |i: usize| c.get(i).and_then(|v| v.parse().ok()).unwrap_or(0.0);
            Some((c.get(1)?.parse().ok()?, (number(3), number(9))))
        })
        .collect()
}

pub fn json() -> Value {
    let cards = gpu();
    let processes: Vec<Value> = trees(|p| p.name.starts_with("motifsaver"))
        .into_iter()
        .map(|p| {
            let (busy, memory) = cards.get(&p.pid).copied().unwrap_or_default();
            json!({ "pid": p.pid, "name": p.name, "ticks": p.ticks, "memory": p.memory,
                "gpu": busy, "vram": memory })
        })
        .collect();
    let now = std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_secs_f64();
    json!({ "time": now, "processes": processes })
}

const PACKAGES: &[(&str, &str)] = &[
    ("xscreensaver-data", "The basic set"),
    ("xscreensaver-data-extra", "More 2D animations"),
    ("xscreensaver-gl", "3D animations"),
    ("xscreensaver-gl-extra", "More 3D animations"),
];

/// A package's animations have a manual page each, which shows how many should
/// be there.
fn check(files: &str, exists: impl Fn(&str) -> bool) -> (usize, usize) {
    let names: Vec<&str> = files
        .lines()
        .filter_map(|l| l.strip_prefix("/usr/share/man/man6/")?.split_once(".6").map(|(n, _)| n))
        .filter(|name| !name.starts_with("xscreensaver"))
        .collect();
    (names.iter().filter(|name| exists(name)).count(), names.len())
}

pub fn packages() -> Value {
    let list: Vec<Value> = PACKAGES
        .iter()
        .map(|&(name, about)| {
            let out = Command::new("dpkg").args(["-L", name]).output();
            let files = out.ok().filter(|o| o.status.success());
            let installed = files.is_some();
            let (have, expected) = files.map_or((0, 0), |o| {
                check(&String::from_utf8_lossy(&o.stdout), |program| {
                    Path::new("/usr/libexec/xscreensaver").join(program).is_file()
                })
            });
            json!({ "name": name, "about": about, "installed": installed,
                "have": have, "expected": expected })
        })
        .collect();
    json!({ "packages": list })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_programs_are_counted() {
        let files = "/usr/share/man/man6/gears.6x.gz\n/usr/share/man/man6/flame.6x.gz\n/usr/share/doc/x\n";
        assert_eq!(check(files, |name| name == "flame"), (1, 2));
    }
}
