//! The window's pictures, worked out for the size they have on the screen: a
//! night sky over a lit grid with the target for a sun, the name in chrome
//! letters, rounded fields, the Play button and its glow. A pixel is
//! `0xRRGGBB`, the top row comes first.
//!
//! PascalVice's sunset palette: deep violet, orchid and pale lavender.

pub type Colour = [f32; 3];

/// The window behind everything.
pub const INK: u32 = 0x100b1d;
/// A field.
pub const PANEL: u32 = 0x1d1531;
/// A field that cannot be changed now.
pub const PANEL_OFF: u32 = 0x171023;
/// The edge of a field.
pub const EDGE: u32 = 0x40305f;
/// The edge of a field under the mouse.
pub const EDGE_HOT: u32 = 0x8053ae;
pub const ROYAL: u32 = 0x9050d6;
pub const DEEP: u32 = 0x7039aa;
pub const SKY: u32 = 0xd297f5;
pub const PERI: u32 = 0xe4bafb;
pub const ICE: u32 = 0xfff2ff;
/// Answers.
pub const TEXT: u32 = 0xf1e6f8;
/// Questions.
pub const LABEL: u32 = 0xc5abd9;
/// The line that explains.
pub const MUTED: u32 = 0xa58db9;
/// What cannot be chosen now.
pub const DIM: u32 = 0x725c87;

pub const fn rgb(hex: u32) -> Colour {
    [
        ((hex >> 16) & 255) as f32,
        ((hex >> 8) & 255) as f32,
        (hex & 255) as f32,
    ]
}

pub fn mix(a: Colour, b: Colour, share: f32) -> Colour {
    let share = share.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share)
}

pub fn pixel(c: Colour) -> u32 {
    c.iter()
        .fold(0, |all, &v| (all << 8) | v.round().clamp(0.0, 255.0) as u32)
}

/// A colour between stops, each the share of the way at which it is reached.
fn between(stops: &[(f32, u32)], at: f32) -> Colour {
    let next = stops
        .iter()
        .position(|s| s.0 >= at)
        .unwrap_or(stops.len() - 1)
        .max(1);
    let (a, b) = (stops[next - 1], stops[next]);
    mix(rgb(a.1), rgb(b.1), (at - a.0) / (b.0 - a.0))
}

/// The same number for the same place, between 0 and 1.
fn noise(x: u32, y: u32) -> f32 {
    let mut n = x.wrapping_mul(0x27d4_eb2d) ^ y.wrapping_mul(0x1656_67b1);
    n ^= n >> 15;
    n = n.wrapping_mul(0x85eb_ca6b);
    n ^= n >> 13;
    (n & 0xffff) as f32 / 65535.0
}

const SKY_STOPS: [(f32, u32); 4] = [
    (0.0, 0x080511),
    (0.5, 0x25153c),
    (0.85, 0x522971),
    (1.0, 0xac4976),
];
/// The target's rings from the outside in, as in chea.to's sign.
const RINGS: [(f32, u32); 4] = [
    (1.0, 0xe4bafb),
    (0.78, 0xac5fe1),
    (0.56, 0x7039aa),
    (0.33, 0xd297f5),
];

/// The head of the window: stars, the target low at the right, cut into
/// strips the way a sunset over the sea is, and a lit grid below the horizon.
pub fn header(w: i32, h: i32) -> Vec<u32> {
    let (width, height) = (w as f32, h as f32);
    let horizon = (height * 0.80).round();
    let radius = height * 0.62;
    let (cx, cy) = (width - height * 1.0, horizon);
    let vanish = width * 0.66;
    let mut out = Vec::with_capacity((w * h) as usize);
    for py in 0..h {
        let y = py as f32 + 0.5;
        for px in 0..w {
            let x = px as f32 + 0.5;
            // Darker at the left, where the letters are.
            let shade = 0.55 + 0.45 * (x / width).powf(0.8);
            let colour = if y < horizon {
                let sky = between(&SKY_STOPS, y / horizon).map(|v| v * shade);
                let far = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
                let glow = (1.0 - (far - radius) / (radius * 1.4))
                    .clamp(0.0, 1.0)
                    .powi(2)
                    * 0.5;
                let mut lit = mix(sky, rgb(ROYAL), glow);
                // Stars, fewer near the horizon and none in the glow.
                let star = noise(px as u32, py as u32);
                let room = (1.0 - y / horizon) * (1.0 - glow * 2.0);
                if star > 0.9965 && room > 0.2 {
                    let bright = ((star - 0.9965) / 0.0035) * room;
                    lit = mix(lit, rgb(ICE), bright);
                }
                // The target, cut into strips in its lower half.
                let ring = far / radius;
                if ring < 1.0 + 1.0 / radius {
                    let face = between_rings(ring);
                    let down = (y - (cy - radius)) / radius;
                    let row = (down - 0.55) * 9.0;
                    let half = 0.08 + 0.07 * row.max(0.0);
                    let gap = if row < 0.0 {
                        1.0
                    } else {
                        (((row.fract() - 0.5).abs() - half) * radius / 9.0 + 0.5).clamp(0.0, 1.0)
                    };
                    let edge = (radius - far + 0.5).clamp(0.0, 1.0);
                    lit = mix(lit, face, edge * gap);
                }
                lit
            } else {
                // The grid: lines across, closer together further away, and
                // lines that meet where the target sets.
                let t = (y - horizon) / (height - horizon);
                let floor = mix(rgb(0x24173c), rgb(INK), t.powf(0.6));
                let depth = 1.0 / (t + 0.08);
                let across = ((depth * 1.6).fract() - 0.5).abs();
                let across = ((across - 0.5 + 0.06 / depth.sqrt()) * 6.0).clamp(0.0, 1.0);
                let reach = (x - vanish) / (y - horizon + 2.0) * 0.12;
                let along = ((reach.fract() + 1.0).fract() - 0.5).abs();
                let along = ((along - 0.5 + 0.05) * 8.0 * t.max(0.15)).clamp(0.0, 1.0);
                let line = across.max(along) * (0.35 + 0.65 * (1.0 - t)) * shade;
                let lit = mix(floor, rgb(ROYAL), line * 0.85);
                // The horizon itself glows.
                let near = (1.0 - (y - horizon) / 3.0).clamp(0.0, 1.0);
                mix(lit, rgb(SKY), near * 0.8 * shade)
            };
            out.push(pixel(colour));
        }
    }
    out
}

fn between_rings(ring: f32) -> Colour {
    let mut face = rgb(RINGS[0].1);
    for &(at, colour) in &RINGS {
        if ring <= at {
            face = rgb(colour);
        }
    }
    face
}

/// Letters cut from `mask` (how much each pixel is covered, top row first,
/// `mw` wide) laid on `pixels` (`w` wide) at `(x0, y0)`: a blue glow behind,
/// a dark outline `outline` pixels thick, chrome from pale at the top to
/// royal blue at the bottom and a light inner edge, as on chea.to's sign.
pub fn stamp(pixels: &mut [u32], w: i32, mask: &[u8], mw: i32, x0: i32, y0: i32, outline: i32) {
    let mh = mask.len() as i32 / mw.max(1);
    let at = |x: i32, y: i32| -> f32 {
        if x < 0 || y < 0 || x >= mw || y >= mh {
            0.0
        } else {
            f32::from(mask[(y * mw + x) as usize]) / 255.0
        }
    };
    // Where the letters reach, top and bottom, for the chrome's run.
    let rows: Vec<i32> = (0..mh)
        .filter(|&y| (0..mw).any(|x| at(x, y) > 0.5))
        .collect();
    let (top, bottom) = (
        *rows.first().unwrap_or(&0) as f32,
        *rows.last().unwrap_or(&mh) as f32,
    );
    let glow = blur(mask, mw, mh, (outline * 4).max(2));
    let h = pixels.len() as i32 / w.max(1);
    let chrome = [
        (0.0, 0xfff2ff),
        (0.38, 0xe3b4f2),
        (0.62, 0xbf80f3),
        (1.0, 0x8b48c3),
    ];
    for y in 0..mh {
        for x in 0..mw {
            let (sx, sy) = (x0 + x, y0 + y);
            if sx < 0 || sy < 0 || sx >= w || sy >= h {
                continue;
            }
            let cover = at(x, y);
            let mut outer: f32 = 0.0;
            for dy in -outline..=outline {
                for dx in -outline..=outline {
                    if dx * dx + dy * dy <= outline * outline + outline {
                        outer = outer.max(at(x + dx, y + dy));
                    }
                }
            }
            let halo = glow[(y * mw + x) as usize] * 0.55;
            if cover == 0.0 && outer == 0.0 && halo < 0.01 {
                continue;
            }
            let mut inner: f32 = 1.0;
            for (dx, dy) in [(-1, -1), (0, -1), (-1, 0)] {
                inner = inner.min(at(x + dx, y + dy));
            }
            let index = (sy * w + sx) as usize;
            let back = mix(rgb(pixels[index]), rgb(ROYAL), halo);
            let run = ((y as f32 - top) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
            let face = mix(between(&chrome, run), rgb(ICE), (cover - inner).max(0.0) * 0.8);
            let edged = mix(back, rgb(0x080410), outer);
            pixels[index] = pixel(mix(edged, face, cover));
        }
    }
}

/// `mask` spread out over `r` pixels each way.
fn blur(mask: &[u8], w: i32, h: i32, r: i32) -> Vec<f32> {
    let get = |x: i32, y: i32| f32::from(mask[(y * w + x) as usize]) / 255.0;
    let mut across = vec![0.0; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let (a, b) = ((x - r).max(0), (x + r).min(w - 1));
            across[(y * w + x) as usize] =
                (a..=b).map(|i| get(i, y)).sum::<f32>() / (2 * r + 1) as f32;
        }
    }
    let mut out = vec![0.0; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let (a, b) = ((y - r).max(0), (y + r).min(h - 1));
            out[(y * w + x) as usize] =
                (a..=b).map(|i| across[(i * w + x) as usize]).sum::<f32>() / (2 * r + 1) as f32;
        }
    }
    out
}

/// How much of a pixel lies inside a rectangle `w` by `h` with corners
/// `corner` round, `inset` in from its edges.
fn inside(x: f32, y: f32, w: f32, h: f32, corner: f32, inset: f32) -> f32 {
    let (w, h, corner) = (w - 2.0 * inset, h - 2.0 * inset, (corner - inset).max(0.5));
    let (x, y) = (x - inset, y - inset);
    if x < -0.5 || y < -0.5 || x > w + 0.5 || y > h + 0.5 {
        return 0.0;
    }
    let dx = (corner - x).max(x - (w - corner)).max(0.0);
    let dy = (corner - y).max(y - (h - corner)).max(0.0);
    let edges = (x + 0.5).min(w - x + 0.5).min(y + 0.5).min(h - y + 0.5).clamp(0.0, 1.0);
    (corner - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0).min(edges)
}

/// A rounded field on `back`: `fill` inside a `line` pixels wide `edge`.
pub fn field(w: i32, h: i32, back: u32, fill: u32, edge: u32, corner: f32, line: f32) -> Vec<u32> {
    let (width, height) = (w as f32, h as f32);
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let all = inside(x, y, width, height, corner, 0.0);
            let core = inside(x, y, width, height, corner, line);
            let face = mix(rgb(edge), rgb(fill), core);
            out.push(pixel(mix(rgb(back), face, all)));
        }
    }
    out
}

/// A small arrow pointing down, centred at `(cx, cy)`, `size` pixels from
/// the middle to each end.
pub fn chevron(pixels: &mut [u32], w: i32, cx: f32, cy: f32, size: f32, colour: u32, thick: f32) {
    let h = pixels.len() as i32 / w.max(1);
    let segment = |px: f32, py: f32, a: (f32, f32), b: (f32, f32)| {
        let (vx, vy) = (b.0 - a.0, b.1 - a.1);
        let t = (((px - a.0) * vx + (py - a.1) * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
        ((px - a.0 - t * vx).powi(2) + (py - a.1 - t * vy).powi(2)).sqrt()
    };
    let (left, tip, right) = (
        (cx - size, cy - size * 0.5),
        (cx, cy + size * 0.5),
        (cx + size, cy - size * 0.5),
    );
    let reach = size + thick + 1.0;
    for y in ((cy - reach) as i32).max(0)..((cy + reach) as i32 + 1).min(h) {
        for x in ((cx - reach) as i32).max(0)..((cx + reach) as i32 + 1).min(w) {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let d = segment(px, py, left, tip).min(segment(px, py, tip, right));
            let cover = (thick * 0.5 - d + 0.5).clamp(0.0, 1.0);
            if cover > 0.0 {
                let i = (y * w + x) as usize;
                pixels[i] = pixel(mix(rgb(pixels[i]), rgb(colour), cover));
            }
        }
    }
}

/// The Play button on `back` (a pixel for each of its own, so that its
/// round corners show what is behind them), lighter under the mouse, with a
/// light ring inside when it has the focus.
pub fn button(
    w: i32,
    h: i32,
    back: &[u32],
    pressed: bool,
    enabled: bool,
    hot: bool,
    ring: bool,
) -> Vec<u32> {
    let (width, height) = (w as f32, h as f32);
    let corner = height * 0.22;
    let (left, right) = if enabled {
        (rgb(DEEP), rgb(ROYAL))
    } else {
        (rgb(0x251a38), rgb(0x3d2b54))
    };
    let shade = if pressed {
        0.82
    } else if hot && enabled {
        1.12
    } else {
        1.0
    };
    let mut out = Vec::with_capacity((w * h) as usize);
    for (py, row) in back.chunks(w.max(1) as usize).enumerate().take(h as usize) {
        for (px, &behind) in row.iter().enumerate() {
            let (x, y) = (px as f32 + 0.5, py as f32 + 0.5);
            let all = inside(x, y, width, height, corner, 0.0);
            let mut face = mix(left, right, x / width).map(|v| v * shade);
            // A gloss over the upper part.
            if y < height * 0.45 && enabled {
                let gloss = 0.16 * (1.0 - y / (height * 0.45));
                face = mix(face, rgb(ICE), gloss);
            }
            // A thin light line along the edge, brighter at the top.
            let lip = (all - inside(x, y, width, height, corner, 1.0)).max(0.0)
                * if y < height * 0.5 { 0.5 } else { 0.15 };
            face = mix(face, rgb(PERI), lip);
            if ring {
                let band = inside(x, y, width, height, corner, 3.0)
                    - inside(x, y, width, height, corner, 4.5);
                face = mix(face, rgb(ICE), band.max(0.0) * 0.7);
            }
            out.push(pixel(mix(rgb(behind), face, all)));
        }
    }
    out
}

/// The ground around the Play button: violet light that fades out from a
/// rounded rectangle `spread` pixels in from each side.
pub fn glow(w: i32, h: i32, spread: i32, strength: f32) -> Vec<u32> {
    let (width, height, s) = (w as f32, h as f32, spread as f32);
    let (iw, ih) = (width - 2.0 * s, height - 2.0 * s);
    let corner = ih * 0.22;
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let (x, y) = (x as f32 + 0.5 - s, y as f32 + 0.5 - s);
            // How far out of the button this pixel is, 0 at its edge.
            let dx = (corner - x).max(x - (iw - corner)).max(0.0);
            let dy = (corner - y).max(y - (ih - corner)).max(0.0);
            let far = ((dx * dx + dy * dy).sqrt() - corner).max(0.0);
            let light = (1.0 - far / s).clamp(0.0, 1.0).powi(2) * strength;
            out.push(pixel(mix(rgb(INK), rgb(ROYAL), light)));
        }
    }
    out
}

/// The bar that shows work going on: `share` of it done, or, when that is not
/// known, a piece that runs across it, at `phase` (0 to 1) of its way.
pub fn bar(w: i32, h: i32, share: Option<f32>, phase: f32) -> Vec<u32> {
    let (width, height) = (w as f32, h as f32);
    let corner = height * 0.5;
    let (from, to) = match share {
        Some(share) => (0.0, share.clamp(0.0, 1.0) * width),
        None => {
            let piece = width * 0.28;
            let at = phase.fract() * (width + piece) - piece;
            (at.max(0.0), (at + piece).min(width))
        }
    };
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
            let all = inside(x, y, width, height, corner, 0.0);
            let on = (x - from + 0.5).clamp(0.0, 1.0) * (to - x + 0.5).clamp(0.0, 1.0);
            let lit = mix(rgb(ROYAL), rgb(SKY), x / width);
            let face = mix(rgb(PANEL), lit, on);
            out.push(pixel(mix(rgb(INK), face, all)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(p: u32) -> f32 {
        let [r, g, b] = rgb(p)
            .map(|v| v / 255.0)
            .map(|v| ((v + 0.055) / 1.055).powf(2.4));
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    #[test]
    fn the_pictures_have_the_size_asked_for() {
        for (w, h) in [(1, 1), (468, 128), (936, 256)] {
            let n = (w * h) as usize;
            assert_eq!(header(w, h).len(), n);
            assert_eq!(button(w, h, &vec![INK; n], false, true, false, false).len(), n);
            assert_eq!(field(w, h, INK, PANEL, EDGE, 6.0, 1.0).len(), n);
            assert_eq!(bar(w, h, None, 0.3).len(), n);
            assert_eq!(bar(w, h, Some(0.5), 0.0).len(), n);
        }
        assert_eq!(glow(60, 40, 10, 0.5).len(), 2400);
    }

    #[test]
    fn a_button_has_round_corners_and_white_letters_show_on_it() {
        let (w, h) = (420, 44);
        for hot in [false, true] {
            let b = button(w, h, &vec![INK; (w * h) as usize], false, true, hot, false);
            assert_eq!(b[0], INK);
            for x in [6, w / 2, w - 7] {
                let contrast = 1.05 / (light(b[(h / 2 * w + x) as usize]) + 0.05);
                assert!(contrast > 4.0, "{contrast} at {x}, hot={hot}");
            }
        }
    }

    #[test]
    fn the_answers_and_questions_can_be_read_on_a_field() {
        for text in [TEXT, LABEL] {
            let contrast = (light(text) + 0.05) / (light(PANEL) + 0.05);
            assert!(contrast > 7.0, "{text:06x}: {contrast}");
        }
        let contrast = (light(MUTED) + 0.05) / (light(INK) + 0.05);
        assert!(contrast > 4.5, "{contrast}");
    }

    #[test]
    fn letters_on_the_header_are_drawn_where_the_mask_says() {
        let (w, h) = (40, 20);
        let mut pixels = vec![INK; (w * h) as usize];
        let mut mask = vec![0u8; 10 * 10];
        for y in 3..7 {
            for x in 3..7 {
                mask[y * 10 + x] = 255;
            }
        }
        stamp(&mut pixels, w, &mask, 10, 5, 5, 1);
        // Covered: light chrome. Just outside it: the dark outline.
        assert!(light(pixels[(10 * w + 10) as usize]) > 0.2);
        assert!(light(pixels[(7 * w + 7) as usize]) < 0.02);
        // Far away: untouched.
        assert_eq!(pixels[(19 * w + 39) as usize], INK);
    }
}
