# XScreenSaver animations

MotifSaver can show the animations of
[XScreenSaver](https://www.jwz.org/xscreensaver/). You need only the programs,
not the XScreenSaver daemon.

## Get them

On Ubuntu and Debian:

```
sudo apt install xscreensaver-data xscreensaver-data-extra xscreensaver-gl xscreensaver-gl-extra
```

The **XScreenSaver** page shows what each package gave you. If it says animations
are missing from disk although the package is installed, add `--reinstall`:

```
sudo apt install --reinstall xscreensaver-data xscreensaver-data-extra xscreensaver-gl xscreensaver-gl-extra
```

## Use them

1. On the **XScreenSaver** page, click **Make preview pictures**. A small window
   in the corner shows each animation for 4 to 15 seconds, longer for those
   slow to start, so a few hundred take a quarter of an hour or more. Do not
   cover it.
2. On **Scenes**, choose the **XScreenSaver** filter.
3. Click a picture to preview, **Use**, or switch on **Take turns** for several.

From a terminal: `motifsaver set scene xscreensaver:gears`.

## What to expect

- An animation runs once, at most 1920 pixels wide, and is stretched over every
  screen. This saves memory and processor time; fine lines look a little softer.
  See [memory and processor use](../README.md#memory-and-processor-use).
- Some draw nothing under XWayland, or only after a while. They get no picture.
- Those that need a picture of your desktop are left out.
- They run at their own speed, and speed and colour settings do not apply.
- With NVIDIA, the 3D ones are drawn through Mesa's Vulkan bridge (zink), which
  needs `mesa-vulkan-drivers`.

A copy of XScreenSaver somewhere else can be used by setting
`MOTIFSAVER_XSCREENSAVER` to the folder holding its `libexec` and `share`.
