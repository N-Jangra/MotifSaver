//! `motifsaver web`: the settings page, served on this computer only.

use crate::{ask, bench, settings, stats};
use anyhow::{bail, Context, Result};
use saver_daemon::rules;
use saver_scenes::config::{self, Colour, Config};
use saver_scenes::{hacks, playlist, MEDIA, MEDIA_DESCRIPTION, SCENES};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Duration;

const PORT: u16 = 7879;
const PAGE: &str = include_str!("web.html");
const ICON: &str = include_str!("../../../packaging/motifsaver.svg");

macro_rules! thumbs {
    ($($name:literal),*) => {
        &[$(($name, include_bytes!(concat!("../thumbs/", $name, ".jpg")))),*]
    };
}
/// A picture of each built-in scene, taken from a preview.
const THUMBS: &[(&str, &[u8])] = thumbs!(
    "matrix-rain", "wave", "glitch", "shimmer", "scan", "starfield", "snow", "rain", "fireflies",
    "aurora", "logo", "pipes", "plasma", "fractal", "life", "clock", "clock-date",
    "pong", "tennis", "snake", "bricks", "galaxy", "fireworks", "bubbles", "aquarium",
    "tunnel", "solids", "balls", "message", "system",
    "binary", "hex", "letters", "hockey", "racing", "maze", "sunset", "mountains", "leaves", "fire", "lissajous", "spirograph", "kaleidoscope", "hexagons", "analog-clock", "calendar", "countdown", "quotes",
    "noughts", "four-in-row", "reversi", "boxes", "billiards", "penalty", "hoops", "lander",
    "vortex", "typing", "planets", "storm", "cubes", "tree", "network", "rings",
    "archery", "bowling", "darts", "horse-race", "meteor-dodge", "hurdles", "fishing", "balloons", "tug-of-war", "fruit-catch", "ocean", "volcano", "waterfall", "butterflies", "flock", "forest", "jellyfish", "desert", "lighthouse", "meadow", "decode", "marquee", "helix", "globe", "donut", "ascii-sphere", "ascii-heart", "ascii-knot", "ascii-mobius", "ascii-shell", "ascii-vase", "ascii-rings", "ascii-planet", "terminal", "pi", "flaps", "morse", "keyboard", "seeds", "metaballs", "snowflake", "harmonograph", "epicycles", "cells", "ripples", "gears", "triangles",
    "ball-pit", "ricochet", "split-balls", "triple-pendulum", "cradle", "ribbons", "string-art", "flow-lines", "squares", "polygons",
    "warp-grid", "moire", "spiral", "starburst", "weave", "orbits", "worms", "equalizer", "peg-board", "sort-bars",
    "ascii-fire", "ascii-cube", "ascii-waves", "ascii-tunnel", "loading-bars", "ascii-fireworks", "block-clock", "word-spiral", "ascii-stars", "elements", "stacker", "swarm", "flyer", "minesweeper", "tile-merge", "memory-match", "fruit-reels", "blossom", "campfire", "hot-air", "duck-pond", "whale", "dandelion", "windmills", "comet", "tornado", "spider-web", "wire-globe", "torus-knot", "hypercube", "roses", "dragon-curve", "hilbert", "truchet", "superformula", "star-polygons", "mobius", "lava-lamp", "lorenz", "julia", "interference", "automaton", "ant-trail", "contours", "chevrons", "gravity-wells", "phyllo-bloom", "binary-clock", "word-clock", "day-progress", "year-progress", "moon-phase", "world-clock", "battery", "memory-use", "cpu-load", "disk-space", "name-wave", "neon-sign", "typewriter", "ticker", "name-rain", "name-orbit", "countdown-ring", "quote-cards", "message-balloons", "name-lights",
    "binary-horizon", "binary-ring", "substrate", "abstractile", "braid", "wandering-roots", "interaggregate", "silk", "coral", "hopalong", "stone-tunnel", "block-tube", "wire-tunnel", "ring-run", "hyperspace", "checker-tunnel", "hex-tunnel", "magma-tunnel", "neon-corridor", "twist-tunnel", "anaglyph", "cube-wave", "icosahedron", "ring-torus", "mountain-flight", "cube-swarm", "menger-sponge", "plumbing", "methane", "ripple-sheet",
    "demon", "petri", "cloud-life", "reaction", "squiral", "ink-blot", "vermiculate", "hex-trail", "fern", "qix", "munching-squares", "quasicrystal", "voronoi", "cynosure", "deco", "hypnowheel", "rotozoom", "marbling", "pop-squares", "flurry", "ridge-lines", "sonar", "film-leader", "apollonian", "eight-queens", "tower-of-hanoi", "sierpinski-pyramid", "geodesic", "klein-bottle", "fiber-lamp",
    "ascii-aquarium", "steam-train", "ascii-rocket", "ascii-city", "ascii-dial", "ascii-life", "ascii-plasma", "dominoes", "skee-ball", "kinetic-grid", "week-progress", "month-progress", "hour-progress", "unix-time", "uptime", "roman-clock", "colour-clock", "ring-clock", "network-traffic", "temperature", "bouncing-name", "name-reflection", "name-matrix", "marquee-bulbs", "chalkboard", "sticky-note", "name-3d", "quote-scroll", "countdown-flip", "name-confetti", "maze-carver", "sandpile", "turmites", "forest-fire", "mondrian", "lightning", "branching-tree", "circle-packing", "spirograph-layers", "drip-painting", "de-jong", "clifford", "frost", "percolation", "circuit-board", "mosaic", "triangle-tunnel", "star-tunnel", "ice-cave", "circuit-tunnel", "honeycomb-tunnel", "rainbow-tunnel", "data-tunnel", "square-gates", "helix-run", "rail-tunnel", "nested-octahedra", "gyroscope", "solar-system", "dice", "city-flight", "spring", "point-sphere", "twisty-cube", "cube-spiral", "shard-storm",
    "barrel-tunnel", "wormhole", "plasma-tube", "zebra-tunnel", "diamond-lattice", "sea-tube", "candy-tunnel", "crystal-mine", "hatch-tunnel", "brick-sewer", "hex-gates", "star-gates", "asteroid-tube", "neon-road", "octagon-corridor", "cube-flight", "chain-links", "saturn", "pyramid-desert", "carousel", "spiral-stairs", "engine-pistons", "trefoil", "crystal-cluster", "glass-box", "word-heart", "gem-swap", "bubble-cannon", "pinball", "tower-guard", "mini-golf", "road-crossing", "curling", "crate-push", "slalom", "trail-duel", "koi-pond", "moonlit-lake", "misty-peaks", "bamboo-grove", "sea-turtle", "wheat-field", "icebergs", "savanna", "dragonflies", "geyser", "pearl-torus", "twisted-torus", "liquid-orb", "supershape", "satin-knot", "pearl-shell", "gimbal-rings", "dot-swell", "point-morph", "neon-bloom", "flow-field", "watercolour", "guilloche", "wood-rings", "folding-coral", "leaf-veins", "ink-ridges", "penrose-tiles", "light-loom", "slime-mould", "torii-path", "highway-tunnel", "book-well", "trench-run", "slot-canyon", "whale-ribs", "blood-stream", "cloud-passage", "glowworm-cave", "dust-funnel",
    "hourglass", "marble-run", "pin-art", "floating-isle", "ferris-wheel", "kinetic-mobile", "pendulum-wave", "potters-wheel", "satellite", "jelly-cube", "origami-cranes", "chess-opening", "xylophone", "lantern-rise", "black-hole", "wisteria-walk", "glass-nave", "water-slide", "mushroom-burrow", "iris-gates", "soap-film", "bokeh-drift", "paper-waves", "swing-chorus", "arc-dance", "ribbon-sphere", "cut-gem", "bead-swing", "twist-stack", "circle-bloom", "peacock", "hummingbird", "solar-eclipse", "octopus", "snow-cabin", "ascii-octopus", "ascii-owl", "ascii-cat", "ascii-dragon", "ascii-ghost",
    "word-manta-ray", "word-jellyfish", "word-phoenix", "word-flower", "word-butterfly", "word-swan", "word-universe", "word-aurora", "word-black-hole", "word-compass", "word-crane", "word-dna", "word-dragon", "word-eiffel", "word-ferris-wheel", "word-hourglass", "word-infinity", "word-koi", "word-lanterns", "word-lotus", "word-moon", "word-peacock", "word-sakura", "word-snow-globe", "word-stag", "word-supernova", "word-whale", "word-living-tree", "word-thousand-forms", "beach-volleyball", "cricket", "boxing", "high-jump", "ski-jump", "zen-garden", "climbing-vine", "star-chart", "paper-quilling", "river-meander",
    "word-lion", "word-elephant", "word-tiger", "word-howling-wolf", "word-owl", "word-galloping-horse", "word-leaping-dolphin", "word-sea-turtle", "word-rocket-launch", "word-sailing-ship", "word-lighthouse", "word-castle", "word-mountain-sunrise", "word-guitar", "word-music-notes", "word-hot-air-balloon", "word-windmill", "word-saturn", "word-rose", "word-rainy-umbrella", "name-swarm", "name-skywriting", "name-liquid", "name-blocks", "name-spotlight", "message-lightbox", "message-road-sign", "message-cross-stitch", "message-bottle", "fortune-cookie", "quote-book", "quote-stars", "countdown-tear-off", "countdown-launch", "countdown-cake", "year-dots", "season-orbit", "daylight-globe", "planets-today", "star-time", "julian-date", "until-weekend", "cpu-cores", "cpu-speed", "memory-breakdown", "swap-space", "disk-activity", "pressure-stall", "interrupt-pulse", "displays",
    "word-panda", "word-penguin", "word-giraffe", "word-octopus", "word-bonsai", "word-steam-train", "word-pirate-skull-flag", "word-coffee-cup", "word-earth", "word-fireworks", "name-fireworks", "name-stained-glass", "name-circuit", "message-blimp", "message-fridge-magnets", "message-frosted-window", "quote-gallery", "quote-split-flap", "countdown-trail", "countdown-marble-jar", "message-sand",
    "cache-ladder", "fan-speed", "screen-brightness", "core-sleep", "battery-health", "power-draw", "task-swarm", "kernel-modules", "usb-devices", "mars-clock"
);

/// Two requests must not rewrite the settings file at once.
static SAVING: Mutex<()> = Mutex::new(());
/// The app window's address. Chrome makes the window's name, by which the dock
/// finds our icon, out of it: `chrome-127.0.0.1__motifsaver-Default`.
const APP_PATH: &str = "/motifsaver";
/// Making preview pictures, or benchmarking; one at a time.
static JOB: Mutex<Option<Child>> = Mutex::new(None);
/// The preview opened from the page, if any.
static PREVIEW: Mutex<Option<Child>> = Mutex::new(None);

pub fn run(options: &[&str]) -> Result<()> {
    let (mut port, mut open) = (PORT, false);
    let mut options = options.iter();
    while let Some(&option) = options.next() {
        match option {
            "--open" => open = true,
            "--port" => port = options.next().context("--port needs a number")?.parse()?,
            other => bail!("unknown option '{other}'"),
        }
    }
    let address = format!("http://127.0.0.1:{port}");
    let listener = match TcpListener::bind(("127.0.0.1", port)) {
        Ok(listener) => listener,
        // Already serving, so the app menu entry only has to show it.
        Err(error) if open && error.kind() == std::io::ErrorKind::AddrInUse => {
            show(&address);
            return Ok(());
        }
        Err(error) => return Err(error).context(format!("could not listen on port {port}")),
    };
    println!("MotifSaver settings: {address}  (Ctrl+C to close)");
    if open {
        show(&address);
    }
    for stream in listener.incoming().flatten() {
        std::thread::spawn(move || {
            if let Err(error) = handle(stream, port) {
                eprintln!("web: {error:#}");
            }
        });
    }
    Ok(())
}

/// A window of its own if there is a Chromium browser, else a browser tab.
fn show(address: &str) {
    for browser in ["google-chrome", "chromium", "chromium-browser", "brave-browser", "microsoft-edge"] {
        let app = Command::new(browser)
            .arg(format!("--app={address}{APP_PATH}"))
            .args(["--profile-directory=Default", "--window-size=1200,820"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
        if let Ok(mut child) = app {
            std::thread::spawn(move || child.wait());
            return;
        }
    }
    if let Err(error) = Command::new("xdg-open").arg(address).status() {
        eprintln!("open {address} yourself ({error})");
    }
}

fn handle(mut stream: TcpStream, port: u16) -> Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new(stream.try_clone()?).take(64 * 1024);
    let mut request = String::new();
    reader.read_line(&mut request)?;
    let (mut host_ok, mut from_page, mut length) = (false, false, 0usize);
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim();
        match name.to_ascii_lowercase().as_str() {
            // Rejects other websites that point their own name at 127.0.0.1.
            "host" => {
                host_ok = value == format!("127.0.0.1:{port}") || value == format!("localhost:{port}")
            }
            // Other websites cannot send this header without permission.
            "x-motifsaver" => from_page = true,
            "content-length" => length = value.parse().unwrap_or(0),
            _ => {}
        }
    }
    let mut body = vec![0; length.min(16 * 1024)];
    reader.read_exact(&mut body)?;
    let body = String::from_utf8_lossy(&body);
    let lines: Vec<&str> = body.lines().collect();

    let mut words = request.split(' ');
    let (method, path) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let thumb = path
        .strip_prefix("/thumb/")
        .and_then(|file| file.strip_suffix(".jpg"))
        .and_then(|name| THUMBS.iter().find(|(known, _)| *known == name));
    let missing = || ("404 Not Found", "text/plain", b"not found".to_vec());
    let answer = |value: Value| ("200 OK", "application/json", value.to_string().into_bytes());
    let (status, kind, reply) = match (method, path) {
        _ if !host_ok => ("403 Forbidden", "text/plain", b"forbidden".to_vec()),
        ("GET", "/" | APP_PATH) => ("200 OK", "text/html; charset=utf-8", PAGE.into()),
        ("GET", _) if path.starts_with("/hack-thumb/") => hack_thumbnail(&path["/hack-thumb/".len()..])
            .map(|jpeg| ("200 OK", "image/jpeg", jpeg))
            .unwrap_or_else(missing),
        ("GET", "/icon.svg") => ("200 OK", "image/svg+xml", ICON.into()),
        ("GET", _) if thumb.is_some() => match thumb {
            Some((_, jpeg)) => ("200 OK", "image/jpeg", jpeg.to_vec()),
            None => missing(),
        },
        ("POST", _) if !from_page => missing(),
        ("POST", "/state") => answer(state()),
        ("POST", "/resources") => answer(stats::json()),
        ("POST", "/xscreensaver") => answer(stats::packages()),
        ("POST", "/cache") => answer(cache(body.trim() == "clear")),
        ("POST", "/thumbnails") => answer(outcome(job(&["--thumbnails"], "motifsaver-view"))),
        ("POST", "/bench") => answer(outcome(job(&["bench"], "motifsaver"))),
        ("POST", "/cancel") => answer(outcome(cancel())),
        ("POST", "/set") => answer(outcome(set(&lines))),
        ("POST", "/preview") => answer(outcome(preview(&lines))),
        ("POST", "/daemon") => answer(outcome(daemon(body.trim()))),
        ("POST", "/autostart") => answer(outcome(autostart(body.trim() == "on"))),
        ("POST", "/pick") => answer(outcome(pick(body.trim()))),
        ("POST", "/media-thumb") => media_thumbnail()
            .map(|jpeg| ("200 OK", "image/jpeg", jpeg))
            .unwrap_or_else(missing),
        _ => missing(),
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
        reply.len()
    )?;
    stream.write_all(&reply)?;
    Ok(())
}

fn outcome(result: Result<String>) -> Value {
    match result {
        Ok(message) => json!({ "ok": true, "message": message.trim() }),
        Err(error) => json!({ "ok": false, "message": format!("{error:#}") }),
    }
}

fn colour_text(colour: Colour) -> String {
    match colour {
        Colour::Theme => "theme".into(),
        Colour::Rainbow => "rainbow".into(),
        Colour::Single([r, g, b]) => format!("#{r:02x}{g:02x}{b:02x}"),
    }
}

/// Avoids 1.2000000476837158 where the file says 1.2.
fn rounded(number: f32) -> f64 {
    (f64::from(number) * 100.0).round() / 100.0
}

fn settings_json(config: &Config) -> Value {
    let looks: serde_json::Map<String, Value> = config
        .scenes
        .iter()
        .map(|(name, look)| {
            let own = json!({
                "speed": look.speed.map(rounded),
                "colour": look.colour.map(colour_text),
                "brightness": look.brightness.map(rounded),
            });
            (name.clone(), own)
        })
        .collect();
    json!({
        "idle_minutes": config.idle_minutes,
        "scene": config.scene,
        "fps": config.fps,
        "speed": rounded(config.speed),
        "rotate": config.rotate,
        "change_minutes": config.change_minutes,
        "shuffle": config.shuffle,
        "animation": config.animation,
        "each_screen": config.each_screen,
        "media_folder": config.media_folder,
        "ascii": config.ascii,
        "colour": colour_text(config.colour),
        "brightness": rounded(config.brightness),
        "logo_text": config.logo_text,
        "message": config.message,
        "countdown": config.countdown,
        "quotes": config.quotes,
        "system_show": config.system_show,
        "system_fields": saver_scenes::info::FIELDS,
        "logo_picture": config.logo_picture,
        "lock_on_exit": config.lock_on_exit,
        "lock_after_minutes": config.lock_after_minutes,
        "lock_with": config.lock_with,
        "password_ready": saver_daemon::password_ready(),
        "run_on_battery": config.run_on_battery,
        "scenes": looks,
    })
}

/// Everything the page shows.
fn state() -> Value {
    if let Ok(mut preview) = PREVIEW.lock() {
        // Collects a preview that has been closed.
        if preview.as_mut().is_some_and(|child| !matches!(child.try_wait(), Ok(None))) {
            *preview = None;
        }
    }
    let (config, warnings) = config::load();
    let scenes: Vec<Value> = SCENES
        .iter()
        .map(|s| json!({ "name": s.name, "group": s.group, "description": s.description }))
        .chain([json!({ "name": MEDIA, "group": "Yours", "description": MEDIA_DESCRIPTION })])
        .collect();
    let hacks: Vec<Value> = hacks::installed()
        .into_iter()
        .map(|hack| {
            let name = format!("{}{}", hacks::PREFIX, hack.name);
            let picture = hacks::thumbnail_dir()
                .is_some_and(|dir| dir.join(format!("{}.jpg", hack.name)).is_file());
            json!({ "name": name, "title": hack.title, "picture": picture })
        })
        .collect();
    let media = config.media_path().map_or(0, |folder| playlist::files(&folder).len());
    json!({
        "settings": settings_json(&config),
        "warnings": warnings,
        "scenes": scenes,
        "hacks": hacks,
        "media": media,
        "daemon": ask("status").ok(),
        "blank": rules::blank_warning(config.idle_minutes * 60, rules::blank_delay()),
        "busy": busy(),
        "bench": bench::saved(),
        "autostart": autostart_file().is_ok_and(|file| starts_at_login(&file, Path::new(SYSTEM_AUTOSTART))),
    })
}

/// A made preview of an installed animation; nothing else can be asked for.
fn hack_thumbnail(file: &str) -> Option<Vec<u8>> {
    let name = file.split('?').next()?.strip_suffix(".jpg")?;
    let known = hacks::installed().into_iter().any(|hack| hack.name == name);
    std::fs::read(hacks::thumbnail_dir().filter(|_| known)?.join(format!("{name}.jpg"))).ok()
}

/// Whether preview pictures or a benchmark are being made.
fn busy() -> bool {
    let Ok(mut job) = JOB.lock() else { return false };
    if job.as_mut().is_some_and(|child| !matches!(child.try_wait(), Ok(None))) {
        *job = None;
    }
    job.is_some()
}

fn job(args: &[&str], program: &str) -> Result<String> {
    anyhow::ensure!(!busy(), "still working on the last one");
    let child = Command::new(beside(program)?)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        // Cancelling stops what it started too.
        .process_group(0)
        .spawn()
        .with_context(|| format!("starting {program}"))?;
    *JOB.lock().map_err(|_| anyhow::anyhow!("an earlier job failed"))? = Some(child);
    Ok("Started. Small windows will appear while it works.".into())
}

fn cancel() -> Result<String> {
    let job = JOB.lock().map_err(|_| anyhow::anyhow!("an earlier job failed"))?.take();
    stop(job.context("nothing is running")?);
    Ok("Cancelled".into())
}

/// The size of the cache, after deleting it if asked. All of it is made again
/// when needed.
fn cache(clear: bool) -> Value {
    let Some(root) = saver_scenes::cache_dir() else {
        return json!({ "bytes": 0 });
    };
    let thumbs = root.join("thumbs");
    let files = || {
        let pictures = std::fs::read_dir(&thumbs).into_iter().flatten().flatten().map(|e| e.path());
        pictures
            .filter(|path| path.extension().is_some_and(|x| x == "jpg"))
            // Only what we write ourselves.
            .chain([root.join("bench.json"), root.join("last")])
    };
    if clear {
        for file in files() {
            let _ = std::fs::remove_file(file);
        }
    }
    let bytes: u64 = files().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum();
    json!({ "bytes": bytes })
}

/// Key, value and perhaps a scene, one to a line.
fn set(lines: &[&str]) -> Result<String> {
    let _saving = SAVING.lock().map_err(|_| anyhow::anyhow!("a save failed earlier"))?;
    match *lines {
        [key] => settings::change(key, "", None),
        [key, value] => settings::change(key, value, None),
        [key, value, scene] => settings::change(key, value, Some(scene)),
        _ => bail!("nothing to change"),
    }
}

/// A program installed beside this one.
fn beside(name: &str) -> Result<PathBuf> {
    let path = std::env::current_exe()?.with_file_name(name);
    anyhow::ensure!(path.is_file(), "{} is missing", path.display());
    Ok(path)
}

/// Stops a program and whatever it started, which share its process group.
fn stop(mut child: Child) {
    if matches!(child.try_wait(), Ok(None)) {
        let group = format!("-{}", child.id());
        if !Command::new("kill").args(["-TERM", "--", &group]).status().is_ok_and(|s| s.success()) {
            let _ = child.kill();
        }
    }
    let _ = child.wait();
}

/// A scene name, or `--all`, then optionally `fullscreen`.
fn preview(lines: &[&str]) -> Result<String> {
    let (name, fullscreen) = match *lines {
        [name] => (name, false),
        [name, "fullscreen"] => (name, true),
        _ => bail!("no scene to show"),
    };
    let mut command = Command::new(beside("motifsaver-view")?);
    if name == "--all" {
        command.arg("--all");
    } else {
        anyhow::ensure!(saver_scenes::is_name(name), "there is no scene '{name}'");
        command.args(["--scene", name]);
    }
    if !fullscreen {
        command.arg("--window");
    }
    let mut preview = PREVIEW.lock().map_err(|_| anyhow::anyhow!("a preview failed earlier"))?;
    if let Some(old) = preview.take() {
        stop(old);
    }
    let mut child = command.process_group(0).spawn().context("starting motifsaver-view")?;
    // One that cannot start says so at once.
    std::thread::sleep(Duration::from_millis(400));
    if let Some(status) = child.try_wait()? {
        anyhow::ensure!(status.success(), "the preview failed ({status})");
    }
    *preview = Some(child);
    Ok("Preview open. Press a key in it to close it.".into())
}

/// `start` runs the daemon; `show` and `stop` ask it to show or close. `on` and
/// `off` are the page's switch: the daemon now, and at every login.
fn daemon(what: &str) -> Result<String> {
    match what {
        "show" => ask("start"),
        "stop" => ask("stop"),
        "on" => {
            daemon("start")?;
            autostart(true)
        }
        "off" => {
            // With no daemon there is nothing to end, only the login entry.
            if ask("status").is_ok() {
                ask("quit").context("could not stop the service; one started before an update goes at logout")?;
            }
            autostart(false)
        }
        "start" => {
            if ask("status").is_ok() {
                return Ok("already running".into());
            }
            let mut child = Command::new(beside("motifsaverd")?)
                // Closing the page's server must not stop it.
                .process_group(0)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .context("starting motifsaverd")?;
            std::thread::sleep(Duration::from_millis(600));
            if let Some(status) = child.try_wait()? {
                bail!("motifsaverd stopped at once ({status}); run it in a terminal to see why");
            }
            std::thread::spawn(move || child.wait());
            Ok("started".into())
        }
        other => bail!("cannot '{other}'"),
    }
}

/// The login entry, the same file `make autostart` writes.
fn autostart_file() -> Result<PathBuf> {
    let config = config::path()?;
    let base = config.parent().and_then(Path::parent).context("no settings folder")?;
    Ok(base.join("autostart/motifsaver.desktop"))
}

/// What the package installs for every user.
const SYSTEM_AUTOSTART: &str = "/etc/xdg/autostart/motifsaver.desktop";

/// The user's own entry, if there is one, takes the place of the system's.
fn starts_at_login(own: &Path, system: &Path) -> bool {
    match std::fs::read_to_string(own) {
        Ok(entry) => !entry.lines().any(|line| line.trim() == "Hidden=true"),
        Err(_) => system.is_file(),
    }
}

/// A path as one argument of an `Exec` line.
fn quoted(path: &Path) -> Result<String> {
    let path = path.to_str().context("the program's path is not text")?;
    let mut out = String::from("\"");
    for c in path.chars() {
        match c {
            '"' | '`' | '$' | '\\' => out.extend(['\\', c]),
            '%' => out.push_str("%%"),
            '\n' => bail!("the program's path holds a line break"),
            _ => out.push(c),
        }
    }
    out.push('"');
    // The file format takes backslashes once more.
    Ok(out.replace('\\', "\\\\"))
}

fn autostart(on: bool) -> Result<String> {
    let file = autostart_file()?;
    if !on && Path::new(SYSTEM_AUTOSTART).is_file() {
        // The package's entry can only be overridden, not removed.
        std::fs::create_dir_all(file.parent().context("no parent folder")?)?;
        std::fs::write(file, "[Desktop Entry]\nType=Application\nName=MotifSaver\nHidden=true\n")?;
        return Ok("will not start at login".into());
    }
    if !on {
        match std::fs::remove_file(&file) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error.into()),
            _ => return Ok("will not start at login".into()),
        }
    }
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=MotifSaver\nExec={}\nNoDisplay=true\n",
        quoted(&beside("motifsaverd")?)?
    );
    std::fs::create_dir_all(file.parent().context("no parent folder")?)?;
    std::fs::write(file, entry)?;
    Ok("will start at login".into())
}

/// Opens the desktop's chooser for a `folder` or a `picture`; saves the choice.
fn pick(what: &str) -> Result<String> {
    let mut command = Command::new("zenity");
    command.arg("--file-selection");
    let key = match what {
        "folder" => {
            command.args(["--directory", "--title=Videos and pictures for the screensaver"]);
            "media-folder"
        }
        "picture" => {
            command.args(["--title=A picture to bounce", "--file-filter=Pictures | *.png *.jpg *.jpeg *.webp *.bmp"]);
            "logo-picture"
        }
        other => bail!("cannot choose a {other}"),
    };
    let out = command.output().context("no chooser (zenity) found; type the path instead")?;
    // Cancelling prints nothing.
    let chosen = String::from_utf8_lossy(&out.stdout).trim_end_matches('\n').to_string();
    if chosen.is_empty() {
        return Ok(String::new());
    }
    set(&[key, &chosen])
}

/// A small picture of the first file in the media folder, made with `ffmpeg`.
fn media_thumbnail() -> Option<Vec<u8>> {
    let folder = config::load().0.media_path()?;
    let file = match playlist::files(&folder).into_iter().next()? {
        playlist::Item::Picture(path) | playlist::Item::Clip(path) => path,
        _ => return None,
    };
    // Videos often start black, so try one second in first. A picture gives
    // nothing when asked to seek at all, so the second try does not.
    [&["-ss", "1"][..], &[]].iter().find_map(|seek| {
        let out = Command::new("ffmpeg")
            .args(["-loglevel", "quiet", "-nostdin"])
            .args(*seek)
            .arg("-i")
            .arg(&file)
            .args(["-frames:v", "1", "-vf", "scale=360:-2", "-f", "image2pipe", "-c:v", "mjpeg", "-"])
            .output()
            .ok()?;
        (!out.stdout.is_empty()).then_some(out.stdout)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_has_a_thumbnail() {
        for scene in SCENES {
            assert!(THUMBS.iter().any(|(name, _)| *name == scene.name), "{}", scene.name);
        }
    }

    #[test]
    fn the_users_entry_wins_over_the_systems() {
        let dir = std::env::temp_dir().join(format!("motifsaver-login-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (own, system) = (dir.join("own"), dir.join("system"));
        assert!(!starts_at_login(&own, &system));
        std::fs::write(&system, "[Desktop Entry]\n").unwrap();
        assert!(starts_at_login(&own, &system));
        std::fs::write(&own, "[Desktop Entry]\nHidden=true\n").unwrap();
        assert!(!starts_at_login(&own, &system));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_path_is_one_argument() {
        let quoted = quoted(Path::new("/a b/$x/100%")).unwrap();
        assert_eq!(quoted, r#""/a b/\\$x/100%%""#);
    }
}
