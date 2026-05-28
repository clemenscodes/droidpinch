# droidpinch

_Mouse wheel pinch-zoom for Waydroid._

**droidpinch** is a Linux input daemon that creates a virtual multi-touch
touchscreen and translates mouse-wheel scrolls into pinch-zoom gestures
around the cursor. Built for playing Android touchscreen games (e.g. Clash
of Clans) with mouse and keyboard on a Linux PC via [Waydroid](https://waydro.id/).

Sibling project to [joymouse-rs](https://github.com/clemenscodes/joymouse-rs);
same nix + rust workspace style, different problem domain.

---

## How it works

```
[Real mouse scroll wheel]
        |
        v
[evdev reader] ----> [Hyprland focus check]
        |                      |
        v                      v
[pinch state machine] <-- cursor position
        |
        v
[uinput virtual touchscreen (ABS_MT_*)]
        |
        v
[libinput → Hyprland → cage → Waydroid → Android]
```

No patches to Waydroid required. Uses the standard `wl_touch` /
`ABS_MT_*` multi-touch path that real touchscreens already use.

---

## Build

```sh
nix build
```

Or for development:

```sh
nix develop
cargo build --release
```

---

## Run

The daemon needs permission to:
- Read `/dev/input/*` (the physical mouse)
- Write `/dev/uinput` (create the virtual touchscreen)

Easiest: add your user to the `input` group.

```sh
sudo usermod -a -G input $USER
# log out + back in
./result/bin/droidpinch
```

---

## Configuration

Configs live in `~/.config/droidpinch/`:

- `droidpinch.toml` — gesture timing, screen geometry, focus rules
- `bindings.toml` — which input events trigger pinch in/out

See the example files in this repo for defaults.
