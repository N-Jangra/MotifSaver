//! XScreenSaver's animations, when they are installed. Each is a separate
//! program that draws into a window it is given.

use ascii_core::drivers::{self, GpuChoice};
use std::path::{Path, PathBuf};

/// The start of a scene name that means one of these.
pub const PREFIX: &str = "xscreensaver:";
const PROGRAMS: &[&str] = &["/usr/libexec/xscreensaver", "/usr/lib/xscreensaver"];
const DESCRIPTIONS: &str = "/usr/share/xscreensaver/config";
/// These work on a picture of the desktop, which Wayland does not give them.
const NEED_SCREENSHOT: &[&str] = &[
    "antspotlight", "decayscreen", "distort", "flipscreen3d", "gflux", "gleidescope", "jigsaw",
    "mirrorblob", "ripples", "slidescreen", "spotlight", "zoom",
];

pub struct Hack {
    pub name: String,
    pub title: String,
    pub program: PathBuf,
}

/// The title in one of XScreenSaver's settings files.
fn title(xml: &str) -> Option<String> {
    let tag = &xml[xml.find("<screensaver ")?..];
    let tag = &tag[..tag.find('>')?];
    let after = &tag[tag.find("_label=\"")? + "_label=\"".len()..];
    Some(after[..after.find('"')?].to_string())
}

/// Those that have both a program and a settings file.
pub fn installed_in(programs: &Path, descriptions: &Path) -> Vec<Hack> {
    let Ok(entries) = std::fs::read_dir(descriptions) else {
        return Vec::new();
    };
    let mut hacks: Vec<Hack> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_str()?.strip_suffix(".xml")?.to_string();
            let program = programs.join(&name);
            if !program.is_file() || NEED_SCREENSHOT.contains(&name.as_str()) {
                return None;
            }
            let title = title(&String::from_utf8_lossy(&std::fs::read(&path).ok()?))?;
            Some(Hack { name, title, program })
        })
        .collect();
    hacks.sort_by(|a, b| a.name.cmp(&b.name));
    hacks
}

pub fn installed() -> Vec<Hack> {
    // Another copy of XScreenSaver, such as one unpacked or built by hand.
    if let Some(root) = std::env::var_os("MOTIFSAVER_XSCREENSAVER").map(PathBuf::from) {
        return installed_in(&root.join("libexec/xscreensaver"), &root.join("share/xscreensaver/config"));
    }
    PROGRAMS
        .iter()
        .flat_map(|dir| installed_in(Path::new(dir), Path::new(DESCRIPTIONS)))
        .collect()
}

/// Where preview pictures of them are kept, once made.
pub fn thumbnail_dir() -> Option<PathBuf> {
    Some(crate::cache_dir()?.join("thumbs"))
}

const NVIDIA_EGL: &str = "/usr/share/glvnd/egl_vendor.d/10_nvidia.json";
const MESA_EGL: &str = "/usr/share/glvnd/egl_vendor.d/50_mesa.json";

/// Runs an animation so that it can draw into our X11 window under Wayland.
pub fn command(program: &Path) -> std::process::Command {
    let mut command = std::process::Command::new(program);
    // These are X11 programs. Told of Wayland, the 3D ones crash.
    command.env_remove("WAYLAND_DISPLAY").env("EGL_PLATFORM", "x11");
    // NVIDIA's EGL cannot draw into a window another program made, so there go
    // through Mesa, which still uses the card by way of Vulkan.
    // Where the integrated card was asked for, Mesa draws on it by itself.
    let integrated = drivers::gpu_choice() == GpuChoice::Integrated && drivers::hybrid();
    command.envs(drivers::offload_env().iter().copied());
    if !integrated && Path::new(NVIDIA_EGL).is_file() && Path::new(MESA_EGL).is_file() {
        command
            .env("__EGL_VENDOR_LIBRARY_FILENAMES", MESA_EGL)
            .env("MESA_LOADER_DRIVER_OVERRIDE", "zink");
    }
    command
}

/// The hack a scene name such as `xscreensaver:deco` stands for.
pub fn find(scene: &str) -> Option<Hack> {
    let name = scene.strip_prefix(PREFIX)?;
    installed().into_iter().find(|hack| hack.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_what_can_run() {
        let dir = std::env::temp_dir().join(format!("motifsaver-hacks-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let xml = "<?xml?>\n<screensaver name=\"x\" _label=\"Nice Thing\">";
        for name in ["deco", "zoom", "gone"] {
            std::fs::write(dir.join(format!("{name}.xml")), xml).unwrap();
        }
        for name in ["deco", "zoom"] {
            std::fs::write(dir.join(name), b"").unwrap();
        }
        let found = installed_in(&dir, &dir);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].name.as_str(), found[0].title.as_str()), ("deco", "Nice Thing"));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
