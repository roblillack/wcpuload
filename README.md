# wcpuload

A CPU usage monitor for Wayland which is intended to stay minimized all the
time. Its icon shows the current usage in large LCD-style digits above a
chart of the last 16 readings, and its window title the usage as text; in
Canoe, double-clicking the icon turns the backlight on for three seconds.

![wcpuload in canoe](screenshot.png)

A Rust port of WMCPULoad by Seiichi SATO, from the
[Window Maker dockapps collection](https://repo.or.cz/dockapps.git), using its
original pixmaps. It works best in
[Canoe](https://github.com/roblillack/canoe), but should work with any
compositor that supports
[`xdg-toplevel-icon-v1`](https://wayland.app/protocols/xdg-toplevel-icon-v1)
(COSMIC, KWin, …). Linux only.

## Installation

    cargo install wcpuload

Then start it from within your Wayland session:

    wcpuload &

## Usage

    wcpuload [-w] [-d display] [-bn] [-a percent] [-c cpu] [-i interval] [-l color]

* `-a percent`: turn the backlight on while usage is at least `percent`
* `-b`: turn the backlight on
* `-c cpu`: monitor CPU number `cpu` (0 to 99) instead of all of them
* `-d display`: Wayland display socket to use instead of `$WAYLAND_DISPLAY`
* `-i interval`: seconds between updates (default 1)
* `-l color`: backlight color instead of green, as an X11 color name,
  `#RRGGBB` or `rgb:RR/GG/BB`
* `-n`: don't count niced processes as busy
* `-w`: behave like a normal window instead of staying minimized

## License

GPL-2.0-or-later, like WMCPULoad.
