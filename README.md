# wcpuload

A CPU usage monitor for Wayland, meant to stay minimized all the time. Its
window icon shows WMCPULoad's LCD-style face — the current usage in large
digits and a chart of the last 16 readings — and its window title the usage
as text, e.g. `CPU: 23%`.

![wcpuload in canoe](screenshot.png)

A Rust port of WMCPULoad by Seiichi SATO, from the
[Window Maker dockapps collection](https://repo.or.cz/dockapps.git), using its
original pixmaps, built on the [iconlets](https://github.com/roblillack/iconlets) crate.
X11 icon pixmap hints are replaced by the
[`xdg-toplevel-icon-v1`](https://wayland.app/protocols/xdg-toplevel-icon-v1)
protocol, so the compositor must support it (COSMIC, KWin, …). Without it,
wcpuload still runs, but only the window title shows the usage.

Where the compositor has the
[xx-iconlet-v1](https://github.com/roblillack/iconlets#the-xx-iconlet-v1-protocol) protocol (canoe),
wcpuload declares its window an iconlet, which the compositor keeps minimized
and out of window lists and switchers. Activating its icon (double-clicking
it, in canoe) then turns the backlight on for three seconds.

Elsewhere, since Wayland has no initial iconic state and clients can neither
refuse being restored nor see that they are minimized, wcpuload asks to be
minimized right after its window is mapped, and again whenever it gets
activated (which restoring it from the dock/taskbar does). The compositor
decides whether to honor that. It also asks to be left out of window
switchers, through `set_skip_switcher` of KDE's `org_kde_plasma_shell`
protocol where the compositor offers it (KWin). Pass `-w` to make it a
normal, visible window instead.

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
* `-w`: behave like a normal window (no iconlet, don't minimize on startup,
  re-minimize when restored or skip window switchers)

Compared to WMCPULoad, the multi-letter options `-bl` and `-lc` became `-b`
and `-l`, and `-a` needs its percentage. Clicking doesn't toggle the
backlight; activating the icon turns it on for three seconds instead, where
the compositor says when that happens. `-t` and the windowed and broken-WM
modes have no Wayland equivalent.

## Platform

Linux only; usage comes from `/proc/stat`.

## Building

    git clone https://github.com/roblillack/wcpuload
    cd wcpuload
    cargo build --release

The binary ends up in `target/release/wcpuload`.

## License

GPL-2.0-or-later, like WMCPULoad. See [COPYING](COPYING).
