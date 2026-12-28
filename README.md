<p align="center">
  <img src="packaging/motifsaver.svg" alt="MotifSaver icon: a sleeping cat" width="128">
</p>

<h1 align="center">MotifSaver</h1>

A screensaver for GNOME on Wayland. After a set idle time it fills every screen
with animations, your own videos or pictures, and closes at any key or mouse
movement. It is a companion to [MotifWall](https://github.com/N-Jangra/MotifWall) and uses
its renderer.

![Nine of the built-in scenes](examples/highlights.jpg)

It keeps the computer awake while it shows. It can ask for your password, in
its own box with a GNOME extension or with GNOME's lock screen: see
[lock on exit](docs/settings.md#lock-on-exit).

## Features

- 560 built-in [scenes](docs/scenes.md), and [XScreenSaver's animations](docs/xscreensaver.md), 2D and 3D
- Your videos, GIFs and pictures, as they are or as ASCII art
- One scene, or several taking turns or shuffled
- A GTK settings window with light and dark mode, and a command for the terminal
- Settings backups, off until you switch them on
- A choice of integrated or dedicated graphics
- Stays away while a video or presentation asks the system not to go idle
- Optional lock on exit, at once or only after a while, and saves power on battery

## Examples

Scenes in each group: Abstract 50, Characters 50, Games 50, Nature 50,
Shapes 50, Generative 50, Information 50, 3D 50,
Yours 50, Tunnels 50, ASCII animations 60.
Ten from each of the first four:

### Games

![Gem swap, pinball, tower guard, road crossing, curling, slalom, beach volleyball, cricket, boxing and ski jump](examples/games.jpg)

### Nature

![Koi pond, moonlit lake, misty peaks, sea turtle, icebergs, savanna, geyser, peacock, hummingbird and snow cabin](examples/nature.jpg)

### Characters

![Octopus, owl, cat, dragon and ghost in characters, steam train, city, donut, decode and vortex](examples/characters.jpg)

### Shapes

![Pearl torus, twisted torus, liquid orb, supershape, satin knot, pearl shell, gimbal rings, ribbon sphere, cut gem and twist stack](examples/shapes.jpg)

Try one, or make it your screensaver (from a source build, the programs are in
`target/release`):

```
motifsaver preview archery --fullscreen     # a key ends it
motifsaver preview --all                    # step through them all
motifsaver set scene lighthouse             # use one
motifsaver set rotate darts,ocean,gears     # or let several take turns
motifsaver set change-minutes 5             # a new one every 5 minutes
motifsaver set message "Back soon"          # then: set scene message
motifsaver start                            # show it now
```

## Screenshots

| Now showing |
|---|
| ![What the screensaver will show, and the scenes taking turns](examples/page-now.png) |

| Scenes, dark | Scenes, light |
|---|---|
| ![Scenes page in the dark theme](examples/settings-dark.png) | ![Scenes page in the light theme](examples/settings-light.png) |

| Customize | Media |
|---|---|
| ![Speed, colour, message, countdown and system information](examples/page-customize.png) | ![Your own pictures and videos](examples/page-media.png) |

| XScreenSaver | Resources |
|---|---|
| ![Installed XScreenSaver packages](examples/page-xscreensaver.png) | ![Live processor, memory and GPU use](examples/page-resources.png) |

| Settings |
|---|
| ![Idle time, lock and power settings](examples/page-settings.png) |

<details>
<summary>All 560 built-in scenes</summary>

![Every built-in scene](examples/scenes.jpg)

</details>

## Requirements

- GNOME on Wayland (tried on Ubuntu 26.04, GNOME 50; not yet on Debian)
- A GPU with Vulkan or OpenGL
- XWayland, which a standard GNOME install has
- To build: Rust, `make`, `libpam0g-dev`, and the MotifWall source in a folder
  named `motifwall` beside this one (see below)
- For your own videos: `mpv` and `ffmpeg`
- GTK 4.12 or newer (`sudo apt install libgtk-4-dev` to build)
- Optional, for [XScreenSaver's animations](docs/xscreensaver.md):

  ```
  sudo apt install xscreensaver-data xscreensaver-data-extra xscreensaver-gl xscreensaver-gl-extra
  ```

  If the packages are already installed but the **XScreenSaver** page says
  animations are missing, reinstall them:

  ```
  sudo apt install --reinstall xscreensaver-data-extra xscreensaver-gl xscreensaver-gl-extra
  ```

## Get the source

MotifSaver is built against MotifWall's code, so clone both side by side. The
folder name `motifwall` must be in small letters:

```
git clone https://github.com/N-Jangra/MotifWall.git motifwall
git clone https://github.com/N-Jangra/MotifSaver.git motifsaver
cd motifsaver
```

## Install from a package

For Ubuntu 26.04. Build the package, then install it:

```
make deb
sudo apt install ./dist/motifsaver_0.2.0_amd64.deb
```

Log out and back in: the service then starts at every login. Open **MotifSaver**
from the app menu to choose a scene.

If you ran `make menu` or `make autostart` before, run `make uninstall` first,
or those entries take the place of the package's.

To remove it: `sudo apt remove motifsaver` stops it and takes the programs away;
`purge` also deletes the login entry in `/etc/xdg`. Your settings stay in
`~/.config/motifsaver`.

## Install from source

```
make menu
```

This builds MotifSaver and adds it to the app menu. Open it and click
**Turn it on**: it then runs now and at every login. The
**Screensaver** switch beside it does the same; switched off, the background
service ends and stays off at the next login.

The programs run from `target/release` in this folder, so keep it where it is.

GNOME blanks the screen after 5 minutes by default, and MotifSaver starts after
3. If you choose a longer delay, also choose a longer **Screen Blank** under
GNOME Settings › Power. The window warns you about this.

## The settings window

Open **MotifSaver** from the app menu, or run `make gui`.

| Page | What it does |
|---|---|
| Now showing | What the screensaver shows, and how often it changes |
| Scenes | Search, click a picture to preview, **Use**, switch on **Take turns**, or **Edit** one scene: its look, your words, the countdown, what system information shows |
| Customize | Speed, brightness and colour for all scenes; whether two or more screens show the same or different scenes; how often they change, and shuffle |
| Media | Your folder of videos and pictures, ASCII art on or off |
| XScreenSaver | What is installed, how to get the rest, preview pictures |
| Resources | Live processor, memory and GPU use, and a benchmark |
| Settings | Idle time, start at login, lock on exit, graphics card, battery, frame rate, cache, backups |

Automatic backups are off at first. Switch them on under **Settings**, or with
`motifsaver set backups on`. A copy of the settings is then kept before they
change, at most one every five minutes, and the last five are kept in
`~/.config/motifsaver/backups`. Restore one under **Settings**, or with
`motifsaver backup list` and `motifsaver backup restore NAME`.

## Commands

The programs are in `target/release`.

| Command | What it does |
|---|---|
| `motifsaver list` | Lists the scenes; `*` marks the chosen ones |
| `motifsaver preview <scene> [--fullscreen]` | Shows a scene; a key ends it |
| `motifsaver preview --all` | Each in turn; arrows move, Enter chooses |
| `motifsaver set <key> <value> [scene]` | Changes a [setting](docs/settings.md) |
| `motifsaver set screens different` | Each screen shows its own scene from those taking turns (`same` to undo) |
| `motifsaver status` | Waiting, showing, or why it is held back |
| `motifsaver start`, `stop` | Shows or closes it now |
| `motifsaver bench [scene ...]` | Measures what scenes cost |
| `motifsaver backup [now\|list\|restore NAME]` | Earlier copies of the settings |

## How it works

| Program | Job |
|---|---|
| `motifsaverd` | Waits for you to be idle, then starts and stops the view |
| `motifsaver-view` | Draws on every screen, and exits at input |
| `motifsaver` | The command and what the settings window does |
| `motifsaver-gui` | The settings window |

The service waits on GNOME's idle monitor, so it uses a few MB of memory and
no measurable processor time while waiting. Closing the view frees everything it
used.

## Memory and processor use

The built-in scenes are drawn live, frame by frame; they are not recorded video.
Each is a small picture that the display server stretches over the screen, so
the graphics stack is loaded only for the five drawn as characters
(`matrix-rain`, `wave`, `glitch`, `shimmer`, `scan`) and for your own media.
Closing the screensaver frees the memory.

| Showing, on two 4K screens | Memory | Processor (share of one core) | Before |
|---|---|---|---|
| Most built-in scenes | 10 to 35 MB | 10% to 60% | |
| The heaviest (`hourglass`, `ferris-wheel`) | 35 MB | 190% to 270% | |
| The five drawn as characters | about 105 MB | not measured | |
| XScreenSaver, 2D (`binaryring`, `binaryhorizon`) | about 35 MB | about 30% | 220 MB |
| XScreenSaver, 3D (`gears`) | about 240 MB | 3% | |
| `media`, a video (NVIDIA) | 300 to 350 MB | under 5% | 850 MB, 40% |
| `media`, a 4K video as ASCII art | about 440 MB | 140% to 190% | 610 MB |
| Waiting for you to be idle (`motifsaverd`) | about 6 MB | about 0% | |

Measured in December 2026 on one computer (NVIDIA RTX 3050, 8 CPU threads), over
a few seconds each. "Before" is the previous build, where it was measured. The
display server's own use is not counted.

- An XScreenSaver animation runs once, at most 1920 pixels wide, and is stretched
  over every screen. Fine lines look a little softer than at full size. A 3D one
  takes most of its memory for the graphics library, at any size.
- A video uses NVIDIA's VDPAU output, one player for each screen. On other
  cards it uses `mpv`'s usual output, which takes about 420 MB for each screen
  on this computer.

To measure scenes on your computer:

```
motifsaver bench donut ocean lighthouse
```

## Limits

- With GNOME's lock screen, the desktop can show for a moment before it locks.
- Plugging a monitor in or out while it shows has not been tried.
- Touch input has not been tried.
- Some XScreenSaver animations draw little or nothing under XWayland.
- Subfolders of the media folder are not searched.
- The `.deb` has only been built on Ubuntu 26.04, not on Debian.

## Development

| Command | What it does |
|---|---|
| `make build` | Builds the release programs |
| `make test` | Runs the tests |
| `make package` | Builds the Debian package, the same as `make deb` |
| `make clean` | Deletes everything built, including `dist/` |
| `make help` | Lists these commands |
| `make run` | Shows the screensaver from the build |
| `make daemon` | Runs the service in a terminal |
| `make autostart` | Starts the service at login, without the settings window |

`motifsaverd --idle-seconds 20` gives a short idle time for trying it out.

| Folder | Holds |
|---|---|
| `crates/saver-daemon` | Idle watching and rules |
| `crates/saver-view` | Windows, input, showing scenes |
| `crates/saver-scenes` | The scenes and the settings file |
| `crates/saver-cli` | The command and what the settings window does |
| `crates/saver-gui` | The settings window |

## Remove

1. On the **Settings** page, turn **Start at login** off.
2. `make uninstall` stops the service and removes the app menu and login entries.
3. To remove your settings too, delete `~/.config/motifsaver` and
   `~/.cache/motifsaver`.

## More

- [Scenes](docs/scenes.md)
- [Settings](docs/settings.md)
- [XScreenSaver animations](docs/xscreensaver.md)
- [Troubleshooting](docs/troubleshooting.md)

## Licence and credits

MIT; see [LICENSE](LICENSE).

The animations listed as **From XScreenSaver** are by Jamie Zawinski and the
other authors of [XScreenSaver](https://www.jwz.org/xscreensaver/). MotifSaver
contains none of their code: it runs the programs you have installed, and each
keeps its own licence.
