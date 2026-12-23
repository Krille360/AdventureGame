//! Small line drawings written as SVG: paths, boxes, circles, groups and turns. Enough for icons.

use crate::paint::*;
use crate::{hex, Rgb};
use std::f32::consts::{PI, TAU};

fn numbers(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut dot = false;
    let mut flush = |c: &mut String| {
        if let Ok(v) = c.parse::<f32>() {
            out.push(v);
        }
        c.clear();
    };
    for c in s.chars() {
        match c {
            '0'..='9' => cur.push(c),
            '.' => {
                if dot {
                    flush(&mut cur);
                }
                dot = true;
                cur.push(c);
            }
            '-' => {
                if !cur.ends_with('e') {
                    flush(&mut cur);
                    dot = false;
                }
                cur.push(c);
            }
            'e' => cur.push(c),
            _ => {
                flush(&mut cur);
                dot = false;
            }
        }
    }
    flush(&mut cur);
    out
}
/// The flags of an arc may be written without spaces, so they are split off by hand.
fn arcs(s: &str) -> Vec<f32> {
    let mut out = Vec::new();
    let mut rest = s.trim_start_matches([' ', ',']);
    while !rest.is_empty() {
        let k = out.len() % 7;
        if k == 3 || k == 4 {
            out.push(if rest.starts_with('1') { 1.0 } else { 0.0 });
            rest = &rest[1..];
        } else {
            let mut dot = false;
            let end = rest.char_indices().find(|&(i, c)| {
                let stop = !(c.is_ascii_digit() || c == '.' && !dot || c == '-' && i == 0);
                dot |= c == '.';
                stop
            });
            let end = end.map_or(rest.len(), |e| e.0);
            out.push(rest[..end].parse().unwrap_or(0.0));
            rest = &rest[end..];
        }
        rest = rest.trim_start_matches([' ', ',']);
    }
    out
}
/// Reads the `d` of a path.
pub fn path(d: &str) -> Vec<Seg> {
    let mut out: Vec<Seg> = Vec::new();
    let (mut x, mut y, mut sx, mut sy) = (0f32, 0f32, 0f32, 0f32);
    let mut last: Option<(char, f32, f32)> = None;
    let starts: Vec<usize> = d.char_indices().filter(|c| c.1.is_ascii_alphabetic() && c.1 != 'e').map(|c| c.0).chain([d.len()]).collect();
    for w in starts.windows(2) {
        let c = d[w[0]..].chars().next().unwrap();
        let body = &d[w[0] + 1..w[1]];
        let v = if c == 'a' || c == 'A' { arcs(body) } else { numbers(body) };
        let rel = c.is_lowercase();
        let up = c.to_ascii_uppercase();
        let n = match up {
            'M' | 'L' | 'T' => 2,
            'H' | 'V' => 1,
            'C' => 6,
            'S' | 'Q' => 4,
            'A' => 7,
            _ => 0,
        };
        if up == 'Z' {
            out.push(Line(sx, sy));
            (x, y) = (sx, sy);
            last = None;
            continue;
        }
        for (i, q) in v.chunks_exact(n.max(1)).enumerate() {
            let (ox, oy) = if rel { (x, y) } else { (0.0, 0.0) };
            match up {
                'M' => {
                    (x, y) = (ox + q[0], oy + q[1]);
                    if i == 0 {
                        out.push(To(x, y));
                        (sx, sy) = (x, y);
                    } else {
                        out.push(Line(x, y));
                    }
                }
                'L' => {
                    (x, y) = (ox + q[0], oy + q[1]);
                    out.push(Line(x, y));
                }
                'H' => {
                    x = ox + q[0];
                    out.push(Line(x, y));
                }
                'V' => {
                    y = oy + q[0];
                    out.push(Line(x, y));
                }
                'C' | 'S' => {
                    let (a, b, r) = if up == 'C' {
                        (ox + q[0], oy + q[1], &q[2..])
                    } else {
                        let (a, b) = last.filter(|l| l.0 == 'C').map_or((x, y), |l| (2.0 * x - l.1, 2.0 * y - l.2));
                        (a, b, q)
                    };
                    let (e, f) = (ox + r[0], oy + r[1]);
                    (x, y) = (ox + r[2], oy + r[3]);
                    out.push(Cubic(a, b, e, f, x, y));
                    last = Some(('C', e, f));
                    continue;
                }
                'Q' | 'T' => {
                    let (a, b, r) = if up == 'Q' {
                        (ox + q[0], oy + q[1], &q[2..])
                    } else {
                        let (a, b) = last.filter(|l| l.0 == 'Q').map_or((x, y), |l| (2.0 * x - l.1, 2.0 * y - l.2));
                        (a, b, q)
                    };
                    (x, y) = (ox + r[0], oy + r[1]);
                    out.push(Quad(a, b, x, y));
                    last = Some(('Q', a, b));
                    continue;
                }
                'A' => {
                    let (nx, ny) = (ox + q[5], oy + q[6]);
                    arc(&mut out, x, y, q, nx, ny);
                    (x, y) = (nx, ny);
                }
                _ => {}
            }
            last = None;
        }
    }
    out
}
fn arc(out: &mut Vec<Seg>, x0: f32, y0: f32, q: &[f32], x1: f32, y1: f32) {
    let (mut rx, mut ry, phi) = (q[0].abs(), q[1].abs(), q[2].to_radians());
    if rx < 1e-4 || ry < 1e-4 || (x0 - x1).hypot(y0 - y1) < 1e-5 {
        return out.push(Line(x1, y1));
    }
    let (s, c) = phi.sin_cos();
    let (dx, dy) = ((x0 - x1) * 0.5, (y0 - y1) * 0.5);
    let (u, v) = (c * dx + s * dy, -s * dx + c * dy);
    let l = (u / rx).powi(2) + (v / ry).powi(2);
    if l > 1.0 {
        rx *= l.sqrt();
        ry *= l.sqrt();
    }
    let k = (((rx * ry).powi(2) - (rx * v).powi(2) - (ry * u).powi(2)) / ((rx * v).powi(2) + (ry * u).powi(2))).max(0.0).sqrt() * if q[3] == q[4] { -1.0 } else { 1.0 };
    let (cu, cv) = (k * rx * v / ry, -k * ry * u / rx);
    let (cx, cy) = (c * cu - s * cv + (x0 + x1) * 0.5, s * cu + c * cv + (y0 + y1) * 0.5);
    let a0 = ((v - cv) / ry).atan2((u - cu) / rx);
    let mut da = ((-v - cv) / ry).atan2((-u - cu) / rx) - a0;
    if q[4] > 0.5 && da < 0.0 {
        da += TAU;
    } else if q[4] < 0.5 && da > 0.0 {
        da -= TAU;
    }
    let n = (da.abs() / 0.25).ceil().max(1.0) as usize;
    for i in 1..=n {
        let (s2, c2) = (a0 + da * i as f32 / n as f32).sin_cos();
        out.push(if i == n { Line(x1, y1) } else { Line(cx + c * rx * c2 - s * ry * s2, cy + s * rx * c2 + c * ry * s2) });
    }
}
/// The outline of a line of even width with round ends and corners.
pub fn pen(path: &[Seg], width: f32) -> Vec<Seg> {
    let r = width * 0.5;
    let mut out = Vec::new();
    let mut dot = |x: f32, y: f32| {
        for i in 0..12 {
            let a = i as f32 / 12.0 * TAU;
            let (px, py) = (x + a.cos() * r, y + a.sin() * r);
            out.push(if i == 0 { To(px, py) } else { Line(px, py) });
        }
        out.push(Line(x + r, y));
    };
    let mut bars: Vec<[f32; 4]> = Vec::new();
    let (mut x, mut y) = (0.0, 0.0);
    let mut go = |x: &mut f32, y: &mut f32, a: f32, b: f32| {
        if (a - *x).hypot(b - *y) > 1e-4 {
            bars.push([*x, *y, a, b]);
        }
        (*x, *y) = (a, b);
    };
    for s in path {
        match *s {
            To(a, b) => {
                dot(a, b);
                (x, y) = (a, b);
            }
            Line(a, b) => go(&mut x, &mut y, a, b),
            Quad(a, b, c, d) => {
                let (p, q) = (x, y);
                for i in 1..=8 {
                    let (t, u) = (i as f32 / 8.0, 1.0 - i as f32 / 8.0);
                    go(&mut x, &mut y, u * u * p + 2.0 * u * t * a + t * t * c, u * u * q + 2.0 * u * t * b + t * t * d);
                }
            }
            Cubic(a, b, c, d, e, f) => {
                let (p, q) = (x, y);
                for i in 1..=12 {
                    let (t, u) = (i as f32 / 12.0, 1.0 - i as f32 / 12.0);
                    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                    go(&mut x, &mut y, k[0] * p + k[1] * a + k[2] * c + k[3] * e, k[0] * q + k[1] * b + k[2] * d + k[3] * f);
                }
            }
        }
    }
    for b in &bars {
        dot(b[2], b[3]);
    }
    for [x, y, a, b] in bars {
        let l = (a - x).hypot(b - y);
        let (u, v) = ((b - y) / l * r, -(a - x) / l * r);
        out.extend([To(x + u, y + v), Line(a + u, b + v), Line(a - u, b - v), Line(x - u, y - v), Line(x + u, y + v)]);
    }
    out
}

#[derive(Clone)]
struct Style {
    fill: Option<Rgb>,
    stroke: Option<Rgb>,
    width: f32,
    alpha: f32,
    m: [f32; 6],
}
fn colour(v: &str) -> Option<Rgb> {
    let h = v.strip_prefix('#')?;
    if h.len() == 3 {
        let v = u32::from_str_radix(h, 16).ok()?;
        return Some(Rgb((v >> 8 & 15) as u8 * 17, (v >> 4 & 15) as u8 * 17, (v & 15) as u8 * 17));
    }
    Some(hex(u32::from_str_radix(h.get(..6)?, 16).ok()?))
}
fn turn(path: Vec<Seg>, m: [f32; 6]) -> Vec<Seg> {
    let f = |x: f32, y: f32| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
    let g = |s: Seg| match s {
        To(a, b) => To(f(a, b).0, f(a, b).1),
        Line(a, b) => Line(f(a, b).0, f(a, b).1),
        Quad(a, b, c, d) => Quad(f(a, b).0, f(a, b).1, f(c, d).0, f(c, d).1),
        Cubic(a, b, c, d, e, h) => Cubic(f(a, b).0, f(a, b).1, f(c, d).0, f(c, d).1, f(e, h).0, f(e, h).1),
    };
    path.into_iter().map(g).collect()
}
/// Draws the shapes of a picture. The canvas decides scale and place.
pub fn draw(c: &mut Canvas, svg: &str) {
    let mut stack = vec![Style { fill: Some(Rgb(0, 0, 0)), stroke: None, width: 1.0, alpha: 1.0, m: [1., 0., 0., 1., 0., 0.] }];
    for tag in svg.split('<').skip(1) {
        let tag = tag.split('>').next().unwrap_or("");
        if tag.starts_with('/') {
            if stack.len() > 1 && (tag == "/g" || tag == "/svg") {
                stack.pop();
            }
            continue;
        }
        let name = tag.split([' ', '/']).next().unwrap_or("");
        let get = |k: &str| {
            let key = format!(" {k}=\"");
            tag.find(&key).map(|i| tag[i + key.len()..].split('"').next().unwrap_or(""))
        };
        let num = |k: &str| get(k).and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
        let mut s = stack.last().unwrap().clone();
        if let Some(v) = get("fill") {
            s.fill = colour(v);
        }
        if let Some(v) = get("stroke") {
            s.stroke = colour(v);
        }
        if let Some(v) = get("stroke-width").and_then(|v| v.parse().ok()) {
            s.width = v;
        }
        if let Some(v) = get("opacity").and_then(|v| v.parse::<f32>().ok()) {
            s.alpha *= v;
        }
        if let Some(t) = get("transform") {
            for part in t.split(')') {
                let v = numbers(part.split('(').nth(1).unwrap_or(""));
                let q = part.trim();
                let m = if q.starts_with("rotate") && !v.is_empty() {
                    let (sn, cs) = v[0].to_radians().sin_cos();
                    let (x, y) = (*v.get(1).unwrap_or(&0.0), *v.get(2).unwrap_or(&0.0));
                    [cs, sn, -sn, cs, x - cs * x + sn * y, y - sn * x - cs * y]
                } else if q.starts_with("translate") && !v.is_empty() {
                    [1., 0., 0., 1., v[0], *v.get(1).unwrap_or(&0.0)]
                } else if q.starts_with("scale") && !v.is_empty() {
                    [v[0], 0., 0., *v.get(1).unwrap_or(&v[0]), 0., 0.]
                } else {
                    continue;
                };
                let o = s.m;
                s.m = [o[0] * m[0] + o[2] * m[1], o[1] * m[0] + o[3] * m[1], o[0] * m[2] + o[2] * m[3], o[1] * m[2] + o[3] * m[3], o[0] * m[4] + o[2] * m[5] + o[4], o[1] * m[4] + o[3] * m[5] + o[5]];
            }
        }
        let p = match name {
            "g" | "svg" => {
                stack.push(s);
                continue;
            }
            "path" => path(get("d").unwrap_or("")),
            "circle" => ellipse(num("cx"), num("cy"), num("r"), num("r")).to_vec(),
            "ellipse" => ellipse(num("cx"), num("cy"), num("rx"), num("ry")).to_vec(),
            "rect" => {
                let (x, y, w, h) = (num("x"), num("y"), num("width"), num("height"));
                let r = num("rx").min(w * 0.5).min(h * 0.5);
                let mut v = Vec::new();
                for (i, (a, b)) in [(x + w - r, y + r), (x + w - r, y + h - r), (x + r, y + h - r), (x + r, y + r)].into_iter().enumerate() {
                    for k in 0..=4 {
                        let t = (i as f32 - 1.0) * PI / 2.0 + k as f32 * PI / 8.0;
                        let q = (a + t.cos() * r, b + t.sin() * r);
                        v.push(if v.is_empty() { To(q.0, q.1) } else { Line(q.0, q.1) });
                    }
                }
                if let Some(To(a, b)) = v.first().copied() {
                    v.push(Line(a, b));
                }
                v
            }
            "line" => vec![To(num("x1"), num("y1")), Line(num("x2"), num("y2"))],
            _ => continue,
        };
        if let Some(f) = s.fill {
            c.fill(&turn(p.clone(), s.m), Fill::Flat(f, s.alpha));
        }
        if let Some(f) = s.stroke {
            c.fill(&turn(pen(&p, s.width), s.m), Fill::Flat(f, s.alpha));
        }
    }
}
