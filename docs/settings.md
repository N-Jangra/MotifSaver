# Settings

Change them in the settings window, with `motifsaver set <key> <value>`, or in
`~/.config/motifsaver/config.toml`. In the file, keys use `_` instead of `-`.
Automatic backups are off at first (`motifsaver set backups on`). The last five
copies are kept in `~/.config/motifsaver/backups`: see `motifsaver backup list`.
A bad value is reported by `motifsaver status` and its default used.

| Key | Values | Default | Meaning |
|---|---|---|---|
| `idle-minutes` | 1–1440 | 3 | Start after this long without input |
| `scene` | a scene name | `matrix-rain` | What to show |
| `rotate` | `a,b,c` or `none` | none | Scenes that take turns, instead of `scene` |
| `change-minutes` | 0–1440 | 0 | Length of a turn; 0 changes only between starts |
| `shuffle` | on, off | off | Turns in random order |
| `each_screen` | true, false | false | With two or more screens, each shows its own scene from those taking turns (`motifsaver set screens different`) |
| `animation` | loop, reverse, still | loop | How the ASCII animations play |
| `media-folder` | a folder or `none` | none | Your videos and pictures |
| `ascii` | on, off | off | Draw media and picture scenes as ASCII art |
| `fps` | 1–60 | 30 | Frame rate; lower saves power |
| `speed` | 0.1–4 | 1 | Can differ for one scene |
| `brightness` | 0.2–2 | 1 | Can differ for one scene |
| `colour` | `theme`, `rainbow`, `#rrggbb` | theme | Can differ for one scene |
| `logo-text` | words | MotifSaver | For the `logo` scene |
| `message` | words, `\|` for a new line | Back soon | For the `message` scene |
| `countdown` | `"YYYY-MM-DD what"` | the new year | For the `countdown` scene |
| `quotes` | sayings apart by `;` | three reminders | For the `quotes` scene |
| `system-show` | `a,b,c` | model, os, kernel, processor, memory, uptime | For the `system` scene |
| `logo-picture` | a file or `none` | none | Bounces instead of the words |
| `lock-on-exit` | on, off | off | Lock the session when it closes |
| `lock-with` | `auto`, `system`, `password` | auto | Who asks for the password |
| `lock-after` | 0–1440 minutes | 0 | Lock only if it showed this long; 0 locks every time |
| `gpu` | auto, integrated, dedicated | auto | Graphics card to draw with, where there are two |
| `backups` | on, off | off | Keep a copy of the settings before they change |
| `run-on-battery` | on, off | off | Start on battery too |

For one scene, add its name: `motifsaver set speed 2 snow`, and
`motifsaver set speed default snow` to undo it.

## Lock on exit

To be asked for your password only after a longer absence, set
`motifsaver set lock-after 5`, or choose it under **Settings › Ask for
password**. The minutes count from when the screensaver appeared. A closed lid,
suspend or a crashed animation locks at once, whatever the number.

The computer does not blank, lock or suspend by itself while the screensaver
shows. `lock-with` chooses who asks:

- `auto`: the MotifSaver password if its GNOME extension is running, otherwise
  GNOME's lock screen.
- `system`: GNOME's lock screen, when the screensaver closes. The desktop can
  show for a moment first.
- `password`: a password box over the animation. If the extension is not
  running, GNOME's lock screen is used and `motifsaver status` says so.

### MotifSaver password

The package installs the extension and the password checker. From source, run
`make extension`, then
`sudo install -m755 target/release/motifsaver-auth /usr/bin/`. The extension
uses only that system copy, so another program cannot replace it. `make uninstall`
does not remove it; use `sudo rm /usr/bin/motifsaver-auth`. Then log
out and in, and run `gnome-extensions enable motifsaver@local`.

Check first that your password is accepted: run `motifsaver-auth` (from
source, `target/release/motifsaver-auth`) and type it. It should say `correct`.

A closed lid or suspend asks for the password on waking. `motifsaver stop`
does not get past it. If you are ever stuck, press Ctrl+Alt+F3, log in and run
`gnome-extensions disable motifsaver@local`; GNOME's lock screen takes over.

## When it does not start

- an application asks the system not to go idle, such as a playing video
- the screen is locked
- the computer is on battery and `run-on-battery` is off

## Your media

```
motifsaver set media-folder ~/Pictures/Videos
motifsaver set scene media
motifsaver set ascii on          # off plays the original video
motifsaver set change-minutes 2
```

Videos play without sound and still pictures pan and zoom slowly. A file that
cannot be played is skipped; an empty folder shows Matrix rain.
