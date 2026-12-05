//! wcpuload: a CPU usage monitor for Wayland, meant to sit minimized with its
//! window icon showing an LCD-style percentage and chart.
//!
//! Port of WMCPULoad by Seiichi SATO <ssato@sh.rim.or.jp> (GPL-2.0-or-later);
//! the pixmaps are taken verbatim from it.

mod cpu;

use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use cpu::Cpu;
use iconlets::{Iconlet, Image, Status, parse_color};

/// Number of bars in the chart.
const HISTORY: usize = 16;

/// How long activating the icon turns the backlight on.
const FLASH: Duration = Duration::from_secs(3);

/// Which update `interval` seconds long the wall clock is in. Regular
/// updates come right after each multiple of the interval, so each falls in
/// a tick of its own; updates in between, after activating the icon, don't.
fn tick(interval: u64) -> u64 {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    now.as_secs() / interval
}

static BACKLIGHT_ON: &str = include_str!("../icons/backlight_on.xpm");
static BACKLIGHT_OFF: &str = include_str!("../icons/backlight_off.xpm");
static PARTS: &str = include_str!("../icons/parts.xpm");

struct Art {
    on: Image,
    off: Image,
    /// Digits (unlit, then lit), CPU numbers and chart bars.
    parts: Image,
}

impl Art {
    /// Loads the pixmaps, with the backlight in `light` instead of green.
    fn load(light: Option<u32>) -> Art {
        // Like dockapp_blendedcolor(light, -24, -24, -24, 1.0).
        let darker = |c: u32| {
            let ch = |shift: u32| ((c >> shift & 0xFF).saturating_sub(24)) << shift;
            0xFF00_0000 | ch(16) | ch(8) | ch(0)
        };
        let symbols: Vec<(&str, u32)> = light
            .map(|c| vec![("Back0", c), ("Back1", darker(c))])
            .unwrap_or_default();
        let xpm = |src| Image::from_xpm_with(src, &symbols).expect("bad built-in pixmap");
        Art {
            on: xpm(BACKLIGHT_ON),
            off: xpm(BACKLIGHT_OFF),
            parts: xpm(PARTS),
        }
    }

    /// The face as wmcpuload draws it: the latest usage in big digits, the
    /// CPU number if one was picked, and a chart of `history`, newest first.
    fn face(&self, history: &VecDeque<u32>, cpu: Option<usize>, lit: bool) -> Image {
        let mut img = if lit { &self.on } else { &self.off }.clone();
        let parts = &self.parts;

        let usage = history.front().copied().unwrap_or(0).min(100) as usize;
        let row = if lit { 20 } else { 0 };
        let mut digit = |d: usize, x| img.copy_area(parts, d * 10, row, 10, 20, x, 7);
        if usage == 100 {
            digit(1, 5);
            digit(0, 17);
            digit(0, 29);
        } else {
            if usage >= 10 {
                digit(usage / 10, 17);
            }
            digit(usage % 10, 29);
        }

        if let Some(n) = cpu {
            let x = if lit { 50 } else { 0 };
            if n >= 10 {
                img.copy_area(parts, x + n / 10 * 5, 40, 5, 9, 44, 10);
            }
            img.copy_area(parts, x + n % 10 * 5, 40, 5, 9, 50, 10);
        }

        let bar = if lit { 102 } else { 100 };
        for (i, &u) in history.iter().enumerate() {
            let h = 21 * u.min(100) as usize / 100;
            img.copy_area(parts, bar, 21 - h, 2, h, 51 - 3 * i, 54 - h);
        }
        img
    }
}

fn main() {
    let mut backlight = false;
    let mut light = None;
    let mut interval = 1;
    let mut cpu_number = None;
    let mut ignore_nice = false;
    let mut alarm = None;
    let iconlet = Iconlet::new("wcpuload").parse_args(
        "bl:i:c:na:",
        "[-bn] [-a percent] [-c cpu] [-i interval] [-l color]",
        |opt, val| match opt {
            'b' => {
                backlight = true;
                true
            }
            'n' => {
                ignore_nice = true;
                true
            }
            'l' => parse_color(val).map(|c| light = Some(c)).is_some(),
            'i' => val
                .parse()
                .ok()
                .filter(|&n| n > 0)
                .map(|n| interval = n)
                .is_some(),
            'c' => val
                .parse()
                .ok()
                .filter(|&n| n <= 99)
                .map(|n| cpu_number = Some(n))
                .is_some(),
            'a' => val
                .parse()
                .ok()
                .filter(|&n| n <= 100)
                .map(|n| alarm = Some(n))
                .is_some(),
            _ => false,
        },
    );

    let mut cpu = Cpu::new(cpu_number, ignore_nice).unwrap_or_else(|e| iconlet.die(e));
    let art = Art::load(light);
    let mut history = VecDeque::with_capacity(HISTORY + 1);
    let mut sampled = None;
    // Activating the icon turns the backlight on for a moment, like clicking
    // WMCPULoad toggled it.
    let flash_until = Rc::new(Cell::new(None::<Instant>));
    let flash = flash_until.clone();
    iconlet
        .interval(Duration::from_secs(interval))
        .on_activate(move || {
            flash.set(Some(Instant::now() + FLASH));
            Some(FLASH)
        })
        .run(move || {
            // Sample once per interval, also when updating in between.
            let now = tick(interval);
            if sampled != Some(now) {
                sampled = Some(now);
                history.push_front(cpu.usage());
                history.truncate(HISTORY);
            }
            let usage = history[0];
            let flashing = flash_until
                .get()
                .is_some_and(|until| Instant::now() < until);
            // Alarm mode turns the backlight on while usage is high.
            let lit = backlight || flashing || alarm.is_some_and(|a| usage >= a);
            Status {
                title: match cpu_number {
                    Some(n) => format!("CPU {n}: {usage}%"),
                    None => format!("CPU: {usage}%"),
                },
                icon: art.face(&history, cpu_number, lit),
                tooltip: String::new(),
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn history(values: &[u32]) -> VecDeque<u32> {
        values.iter().copied().collect()
    }

    #[test]
    fn pixmaps_parse() {
        let art = Art::load(None);
        assert_eq!((art.on.width, art.on.height), (58, 58));
        assert_eq!((art.off.width, art.off.height), (58, 58));
        assert_eq!((art.parts.width, art.parts.height), (104, 49));
    }

    #[test]
    fn light_color_replaces_the_green() {
        let green = Art::load(None);
        let blue = Art::load(Some(0xFF3050FF));
        assert!(green.on.pixels.contains(&0xFF6EC63B));
        assert!(!blue.on.pixels.contains(&0xFF6EC63B));
        assert!(blue.on.pixels.contains(&0xFF3050FF));
        assert!(blue.on.pixels.contains(&0xFF1838E7));
        assert_eq!(green.off, blue.off);
    }

    #[test]
    fn faces_differ_by_usage_and_keep_their_shape() {
        let art = Art::load(None);
        let mut seen = std::collections::HashSet::new();
        for usage in 0..=100 {
            for lit in [false, true] {
                let face = art.face(&history(&[usage]), None, lit);
                let base = if lit { &art.on } else { &art.off };
                for (a, b) in face.pixels.iter().zip(&base.pixels) {
                    assert_eq!(a >> 24, b >> 24);
                }
                assert!(seen.insert(face.pixels));
            }
        }
    }

    #[test]
    fn chart_grows_with_usage() {
        let art = Art::load(None);
        // Rows of column x that differ from the backdrop; the bars are dotted
        // LCD segments, so only some of their pixels do.
        let changed = |face: &Image, x: usize| -> Vec<usize> {
            (0..58)
                .filter(|&y| face.pixels[y * 58 + x] != art.off.pixels[y * 58 + x])
                .collect()
        };
        // The newest bar is on the right, older ones to its left, all within
        // the 21 rows above y = 54.
        let face = art.face(&history(&[100, 50, 0]), None, false);
        let (full, half) = (changed(&face, 51), changed(&face, 48));
        assert!(full.iter().all(|y| (33..54).contains(y)));
        assert!(half.iter().all(|y| (44..54).contains(y)));
        assert!(full.len() > half.len() && !half.is_empty());
        assert!(changed(&face, 45).is_empty());
        // 16 bars at most, the oldest at x = 6.
        let face = art.face(&history(&[100; HISTORY]), None, false);
        assert_eq!(changed(&face, 6), full);
        assert!(changed(&face, 3).is_empty());
    }

    #[test]
    fn shows_the_cpu_number() {
        let art = Art::load(None);
        let h = history(&[0]);
        let none = art.face(&h, None, false);
        let one = art.face(&h, Some(1), false);
        let eleven = art.face(&h, Some(11), false);
        assert_ne!(none, one);
        assert_ne!(one, eleven);
    }

    /// `WCPULOAD_DUMP=dir cargo test` writes some rendered faces as PAM files.
    #[test]
    fn dump() {
        let Ok(dir) = std::env::var("WCPULOAD_DUMP") else {
            return;
        };
        let art = Art::load(None);
        let ramp = history(&[7, 23, 42, 64, 88, 100, 75, 50, 30, 15, 5, 0, 10, 35, 60, 80]);
        for (name, face) in [
            ("off", art.face(&ramp, None, false)),
            ("on", art.face(&ramp, Some(3), true)),
            ("blue", Art::load(Some(0xFF5080FF)).face(&ramp, None, true)),
        ] {
            let pam = face.scaled(116, 116).to_pam();
            std::fs::write(format!("{dir}/cpu_{name}.pam"), pam).unwrap();
        }
    }
}
