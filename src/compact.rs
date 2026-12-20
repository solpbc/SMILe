// SPDX-License-Identifier: MIT
// Copyright (c) 2026 sol pbc
// Experimental 200-unit profile. The wire contains no host or platform code.
use roxmltree::Node;
use std::fmt::Write;
type Result<T> = std::result::Result<T, String>;
pub const LIMIT: usize = 2304;
const HEAD: usize = 12;
const SHAPE: usize = 14;
const TRACK: usize = 12;
fn word(b: &[u8], p: usize) -> usize {
    u16::from_le_bytes([b[p], b[p + 1]]) as usize
}
fn put(b: &mut [u8], p: usize, v: u16) {
    b[p..p + 2].copy_from_slice(&v.to_le_bytes())
}
fn check(b: &[u8]) -> u16 {
    b.iter()
        .fold(0u16, |a, v| a.wrapping_mul(31).wrapping_add(u16::from(*v)))
}
fn line(n: Node) -> u32 {
    n.document().text_pos_at(n.range().start).row
}
fn allow(n: Node, attrs: &str) -> Result<()> {
    for a in n.attributes() {
        if a.namespace().is_some() || !attrs.split_whitespace().any(|x| x == a.name()) {
            return Err(format!(
                "line {}: unsupported {} on {}",
                line(n),
                a.name(),
                n.tag_name().name()
            ));
        }
    }
    Ok(())
}
fn attr<'a>(n: Node<'a, '_>, key: &str) -> Result<&'a str> {
    n.attribute(key)
        .ok_or_else(|| format!("line {}: missing {key}", line(n)))
}
fn q(s: &str) -> Result<u16> {
    let v = s.parse::<f64>().map_err(|_| "expected number")?;
    if !(0.0..=200.).contains(&v) {
        return Err("outside 0..200".into());
    }
    Ok((v * 16.).round() as u16)
}
fn color(n: Node, key: &str) -> Result<[u8; 3]> {
    let s = attr(n, key)?;
    let invalid = || format!("line {}: {key} needs #rrggbb", line(n));
    let v = s.strip_prefix('#').ok_or_else(invalid)?;
    if v.len() != 6 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(invalid());
    }
    let bytes = u32::from_str_radix(v, 16).unwrap().to_be_bytes();
    Ok([bytes[1], bytes[2], bytes[3]])
}
fn track(n: Node, i: u8) -> Result<[u8; TRACK]> {
    if !n.has_tag_name("animate")
        || n.children().any(|x| x.is_element())
        || !matches!(n.attribute("fill"), None | Some("remove" | "freeze"))
    {
        return Err("only numeric animate".into());
    }
    allow(n, "attributeName begin dur values fill id repeatCount")?;
    let slot = match attr(n, "attributeName")? {
        "cx" => 0,
        "cy" => 1,
        "r" => 2,
        _ => return Err("only cx cy r".into()),
    };
    let mut b = [0; TRACK];
    b[0] = i;
    b[1] = slot;
    match (n.attribute("begin"), n.attribute("repeatCount")) {
        (Some("indefinite"), None) => {
            let id = attr(n, "id")?.as_bytes();
            if id.len() != 1 || !id[0].is_ascii_alphabetic() {
                return Err("use one-letter trigger id".into());
            }
            b[2] = id[0];
            if n.attribute("fill") == Some("freeze") {
                b[3] = 1;
            }
        }
        (None, Some("indefinite")) if n.attribute("id").is_none() => (),
        _ => return Err("expected automatic loop or manual start".into()),
    }
    let s = attr(n, "dur")?;
    let ms = if let Some(v) = s.strip_suffix("ms") {
        v.parse::<u16>().ok()
    } else {
        s.strip_suffix('s')
            .and_then(|v| v.parse::<u16>().ok())
            .and_then(|x| x.checked_mul(1000))
    };
    put(
        &mut b,
        4,
        ms.filter(|x| *x > 0)
            .ok_or("duration in whole ms or seconds")?,
    );
    let keys = attr(n, "values")?
        .split(';')
        .map(|v| q(v.trim()))
        .collect::<Result<Vec<_>>>()?;
    match keys.as_slice() {
        [a, c] => {
            put(&mut b, 6, *a);
            put(&mut b, 10, *c)
        }
        [a, m, c] => {
            b[3] |= 2;
            put(&mut b, 6, *a);
            put(&mut b, 8, *m);
            put(&mut b, 10, *c)
        }
        _ => return Err("need 2 or 3 keys".into()),
    }
    Ok(b)
}
/// Compile the strict, compact SVG subset described in SMILE.md.
pub fn compile(xml: &str, seq: u16) -> Result<Vec<u8>> {
    if xml.len() > 65536 {
        return Err("input size".into());
    }
    crate::Scene::parse(xml)?;
    let d = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let root = d.root_element();
    if !root.has_tag_name("svg")
        || root.descendants().any(|n| {
            (n.is_element() && n.tag_name().namespace() != Some("http://www.w3.org/2000/svg"))
                || (n.is_text() && !n.text().unwrap_or_default().trim().is_empty())
        })
    {
        return Err("expected SVG elements only".into());
    }
    allow(root, "viewBox")?;
    if attr(root, "viewBox")? != "0 0 200 200" {
        return Err(format!(
            "line {}: expected viewBox=\"0 0 200 200\"",
            line(root)
        ));
    }
    if seq == 0 {
        return Err("sequence must be 1..65535".into());
    }
    let mut b = vec![83, 77, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    put(&mut b, 6, seq);
    let mut tracks = vec![];
    for (idx, n) in root.children().filter(|n| n.is_element()).enumerate() {
        let mut row = [0u8; SHAPE];
        let (keys, stroke) = match n.tag_name().name() {
            "rect" if idx == 0 => {
                allow(n, "width height fill")?;
                if attr(n, "width")? != "200"
                    || attr(n, "height")? != "200"
                    || n.children().any(|c| c.is_element())
                {
                    return Err(format!(
                        "line {}: use a static rect with width and height 200",
                        line(n)
                    ));
                }
                b[8..11].copy_from_slice(&color(n, "fill")?);
                continue;
            }
            "circle" => {
                allow(n, "cx cy r fill stroke stroke-width id")?;
                let outline = attr(n, "fill")? == "none";
                if !outline && (n.has_attribute("stroke") || n.has_attribute("stroke-width")) {
                    return Err(format!("line {}: choose fill or stroke", line(n)));
                }
                row[0] = if outline { 2 } else { 1 };
                (&["cx", "cy", "r"][..], outline)
            }
            "line" => {
                allow(n, "x1 y1 x2 y2 stroke stroke-width")?;
                row[0] = 3;
                (&["x1", "y1", "x2", "y2"][..], true)
            }
            tag => {
                return Err(format!(
                    "line {}: unsupported {tag}",
                    d.text_pos_at(n.range().start).row
                ));
            }
        };
        if b[3] >= 150 {
            return Err(format!("line {}: at most 150 shapes", line(n)));
        }
        if stroke {
            row[1] = attr(n, "stroke-width")?
                .parse::<u8>()
                .map_err(|_| format!("line {}: stroke-width needs a whole number", line(n)))?;
            if !(1..=12).contains(&row[1]) {
                return Err(format!("line {}: stroke-width outside 1..12", line(n)));
            }
        }
        row[2..5].copy_from_slice(&color(n, if stroke { "stroke" } else { "fill" })?);
        for (j, key) in keys.iter().enumerate() {
            put(
                &mut row,
                6 + j * 2,
                q(attr(n, key)?).map_err(|e| format!("line {}: {key} {e}", line(n)))?,
            )
        }
        for (j, c) in n.children().filter(|n| n.is_element()).enumerate() {
            if j > 0 || row[0] == 3 || tracks.len() >= 32 {
                return Err(format!("line {}: one track per circle, 32 total", line(c)));
            }
            let tr = track(c, b[3]).map_err(|e| {
                if e.starts_with("line ") {
                    e
                } else {
                    format!("line {}: {e}", line(c))
                }
            })?;
            tracks.push(tr);
        }
        b[3] += 1;
        b.extend(row)
    }
    b[4] = tracks.len() as u8;
    for tr in tracks {
        b.extend(tr)
    }
    if b.len() + 2 > LIMIT {
        return Err(format!("scene uses {} bytes, limit {LIMIT}", b.len() + 2));
    }
    b.extend(check(&b).to_le_bytes());
    Scene::read(&b)?;
    Ok(b)
}
/// Time in milliseconds, manual track ID and optional center in document units.
pub type Trigger = (u64, u8, Option<[f32; 2]>);
#[derive(PartialEq, Eq, Debug)]
pub enum Motion {
    Idle,
    Ambient,
    Burst,
}
/// A view into a validated file. Keep the bytes alive while sampling.
pub struct Scene<'a> {
    b: &'a [u8],
}
impl<'a> Scene<'a> {
    pub fn read(b: &'a [u8]) -> Result<Self> {
        if !(14..=LIMIT).contains(&b.len())
            || b[..3] != [83, 77, 1]
            || b[5] != 0
            || b[11] != 0
            || word(b, 6) == 0
        {
            return Err("header".into());
        }
        let (n, t) = (b[3] as usize, b[4] as usize);
        let end = HEAD + n * SHAPE;
        if n == 0
            || n > 150
            || t > 32
            || b.len() != end + TRACK * t + 2
            || word(b, b.len() - 2) != usize::from(check(&b[..b.len() - 2]))
        {
            return Err("size or checksum".into());
        }
        for r in b[HEAD..end].as_chunks::<SHAPE>().0 {
            if !(1..=3).contains(&r[0])
                || r[5] != 0
                || r[1] > 12
                || (r[0] == 1) != (r[1] == 0)
                || (r[0] != 3 && word(r, 12) != 0)
                || (6..14).step_by(2).any(|i| word(r, i) > 3200)
            {
                return Err("shape".into());
            }
        }
        let mut prev = None;
        let mut used = [false; 128];
        for tr in b[end..b.len() - 2].as_chunks::<TRACK>().0 {
            if tr[0] as usize >= n
                || prev >= Some(tr[0])
                || b[HEAD + SHAPE * tr[0] as usize] == 3
                || tr[1] > 2
                || tr[3] > 3
                || word(tr, 4) == 0
                || (tr[3] & 2 == 0 && word(tr, 8) != 0)
                || (6..12).step_by(2).any(|i| word(tr, i) > 3200)
            {
                return Err("track".into());
            }
            if tr[2] != 0 {
                if !tr[2].is_ascii_alphabetic() || used[tr[2] as usize] {
                    return Err("trigger".into());
                }
                used[tr[2] as usize] = true
            } else if tr[3] & 1 != 0 {
                return Err("loop freeze".into());
            }
            prev = Some(tr[0]);
        }
        Ok(Self { b })
    }
    /// Recover editable SVG. Element names and whitespace from the input are lost.
    pub fn svg(&self) -> String {
        let b = self.b;
        let mut out =
            String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 200 200\">\n");
        let rgb = |p: usize| format!("#{:02x}{:02x}{:02x}", b[p], b[p + 1], b[p + 2]);
        let val = |p| word(b, p) as f32 / 16.;
        writeln!(
            out,
            r#"  <rect width="200" height="200" fill="{}"/>"#,
            rgb(8)
        )
        .unwrap();
        let end = HEAD + SHAPE * b[3] as usize;
        let mut t = end;
        for (i, p) in (HEAD..end).step_by(SHAPE).enumerate() {
            if b[p] == 3 {
                write!(
                    out,
                    r#"  <line x1="{}" y1="{}" x2="{}" y2="{}""#,
                    val(p + 6),
                    val(p + 8),
                    val(p + 10),
                    val(p + 12)
                )
                .unwrap();
            } else {
                write!(
                    out,
                    r#"  <circle cx="{}" cy="{}" r="{}""#,
                    val(p + 6),
                    val(p + 8),
                    val(p + 10)
                )
                .unwrap();
            }
            if b[p] == 1 {
                write!(out, r#" fill="{}""#, rgb(p + 2)).unwrap();
            } else {
                if b[p] == 2 {
                    out.push_str(" fill=\"none\"");
                }
                write!(
                    out,
                    r#" stroke="{}" stroke-width="{}""#,
                    rgb(p + 2),
                    b[p + 1]
                )
                .unwrap();
            }
            if t >= b.len() - 2 || b[t] as usize != i {
                out.push_str("/>\n");
                continue;
            }
            let key = ["cx", "cy", "r"][b[t + 1] as usize];
            let middle = if b[t + 3] & 2 == 0 {
                String::new()
            } else {
                format!("{};", val(t + 8))
            };
            writeln!(out, ">").unwrap();
            write!(
                out,
                r#"    <animate attributeName="{key}" values="{};{middle}{}" dur="{}ms""#,
                val(t + 6),
                val(t + 10),
                word(b, t + 4)
            )
            .unwrap();
            if b[t + 2] == 0 {
                out.push_str(r#" repeatCount="indefinite""#);
            } else {
                write!(out, r#" id="{}" begin="indefinite""#, b[t + 2] as char).unwrap();
                if b[t + 3] & 1 != 0 {
                    out.push_str(r#" fill="freeze""#);
                }
            }
            out.push_str("/>\n  </circle>\n");
            t += TRACK;
        }
        out.push_str("</svg>\n");
        out
    }
    /// Supply triggers in time order. The last event per ID wins.
    pub fn sample(&self, ms: u64, events: &[Trigger], pose: &mut [[f32; 4]]) -> Result<Motion> {
        let b = self.b;
        let end = HEAD + SHAPE * b[3] as usize;
        if pose.len() != usize::from(b[3]) {
            return Err("expected one output per shape".into());
        }
        for (dst, r) in pose.iter_mut().zip(b[HEAD..end].as_chunks::<SHAPE>().0) {
            *dst = std::array::from_fn(|i| word(r, 6 + 2 * i) as f32 / 16.);
        }
        let mut motion = Motion::Idle;
        for tr in b[end..b.len() - 2].as_chunks::<TRACK>().0 {
            let row = &mut pose[tr[0] as usize];
            let dur = word(tr, 4) as u64;
            let mut age = if tr[2] == 0 {
                ms % dur
            } else {
                let Some(&(at, _, origin)) = events
                    .iter()
                    .rev()
                    .find(|(at, k, _)| *at <= ms && *k == tr[2])
                else {
                    continue;
                };
                if tr[1] == 2
                    && let Some(xy) = origin
                {
                    row[..2].copy_from_slice(&xy)
                }
                if ms - at >= dur && tr[3] & 1 == 0 {
                    continue;
                }
                (ms - at).min(dur)
            };
            if age < dur {
                if tr[2] != 0 && age < 1800 {
                    motion = Motion::Burst;
                } else if motion == Motion::Idle {
                    motion = Motion::Ambient;
                }
            }
            let (a, c) = if tr[3] & 2 == 0 {
                (6, 10)
            } else {
                age *= 2;
                if age >= dur {
                    age -= dur;
                    (8, 10)
                } else {
                    (6, 8)
                }
            };
            let x = word(tr, a) as f32;
            let y = word(tr, c) as f32;
            row[tr[1] as usize] = (x + (y - x) * age as f32 / dur as f32) / 16.;
        }
        Ok(motion)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const ONE: &str = include_str!("../art/host-begin.svg");
    const TWO: &str = include_str!("../tests/compact-rings.svg");
    #[test]
    fn wire() {
        let b = compile(ONE, 1).unwrap();
        assert_eq!(
            b,
            [
                83, 77, 1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 1, 0, 105, 221, 255, 0, 64, 6, 64, 6, 128, 1,
                0, 0, 0, 2, 109, 1, 232, 3, 224, 1, 0, 0, 0, 5, 144, 116
            ]
        );
        for n in 0..b.len() {
            assert!(Scene::read(&b[..n]).is_err());
            let mut c = b.clone();
            c[n] ^= 1;
            assert!(Scene::read(&c).is_err())
        }
        for (i, x) in [
            (3, 0),
            (4, 255),
            (26, 1),
            (27, 3),
            (28, 0),
            (29, 8),
            (12, 255),
        ] {
            let mut c = b.clone();
            c[i] = x;
            let sum = check(&c[..38]);
            put(&mut c, 38, sum);
            assert!(Scene::read(&c).is_err())
        }
        assert!(compile(ONE, 0).is_err());
        for unsupported in [
            ONE.replace("24", "250"),
            ONE.replace("indefinite", "1s"),
            ONE.replace("<circle", "<circle opacity=\"0.4\""),
            include_str!("../art/echo.svg").to_string(),
        ] {
            assert!(compile(&unsupported, 2).is_err())
        }
    }
    #[test]
    fn capacity() {
        let mut bytes = vec![83, 77, 1, 143, 24, 0, 255, 255, 0, 0, 0, 0];
        for _ in 0..143 {
            bytes.extend([1, 0, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        }
        for i in 0..24 {
            bytes.extend([i, 2, 0, 2, 255, 255, 1, 0, 128, 0, 1, 0]);
        }
        bytes.extend(check(&bytes).to_le_bytes());
        assert_eq!(bytes.len(), LIMIT);
        let svg = Scene::read(&bytes).unwrap().svg();
        assert_eq!(compile(&svg, 65535).unwrap(), bytes);
        assert!(
            compile(
                &svg.replace(
                    "</svg>",
                    r##"<circle cx="10" cy="10" r="1" fill="#00ccff"/></svg>"##
                ),
                1
            )
            .is_err()
        );
        let demo = include_str!("../art/sunrise.svg");
        for (from, to, reason) in [
            ("#ffbf59", "#ffe", "line 3: fill"),
            ("x1=\"20\"", "x1=\"250\"", "line 6: x1"),
            (
                "stroke-width=\"3\"",
                "stroke-width=\"1.5\"",
                "line 6: stroke-width",
            ),
        ] {
            let err = compile(&demo.replace(from, to), 1).unwrap_err();
            assert!(err.contains(reason), "{err}");
        }
        let packed = compile(demo, 513).unwrap();
        assert_eq!(packed.len(), 258);
        assert_eq!(
            compile(&Scene::read(&packed).unwrap().svg(), 513).unwrap(),
            packed
        );
        assert!(compile(&demo.replace("id=\"b\"", "id=\"a\""), 1).is_err());
    }
    #[test]
    fn compare() {
        for (xml, actions) in [
            (ONE, vec![(100, b'm', None)]),
            (
                TWO,
                vec![
                    (100, b'a', Some([67., 72.])),
                    (420, b'b', Some([124., 110.])),
                    (631, b'a', Some([44., 59.])),
                ],
            ),
            (include_str!("../tests/compact-loop.svg"), vec![]),
        ] {
            let b = compile(xml, 1).unwrap();
            let s = Scene::read(&b).unwrap();
            assert_eq!(compile(&s.svg(), 1).unwrap(), b);
            let mut p = crate::Scene::parse(xml).unwrap().player();
            let mut next = 0;
            for ms in [
                0, 99, 100, 142, 418, 420, 600, 630, 631, 800, 1099, 1100, 1120, 2029, 2031, 8000,
                11000, 51000,
            ] {
                let mut batch = vec![];
                while next < actions.len() && actions[next].0 <= ms {
                    let (t, k, pos) = actions[next];
                    next += 1;
                    let mut send = |id: &'static str, change| {
                        batch.push(crate::Input {
                            at: t as i64,
                            id,
                            change,
                        })
                    };
                    if let Some([x, y]) = pos {
                        let node = if k == b'a' { "left" } else { "right" };
                        send(node, crate::Change::X(x));
                        send(node, crate::Change::Y(y));
                    }
                    send(
                        match k {
                            b'a' => "a",
                            b'b' => "b",
                            _ => "m",
                        },
                        crate::Change::Begin,
                    )
                }
                let wake = p.advance(ms as i64, 200., 200., &batch).unwrap();
                let mut pose = vec![[0.; 4]; usize::from(b[3])];
                let awake = s.sample(ms, &actions, &mut pose).unwrap() != Motion::Idle;
                assert_eq!(awake, wake != crate::Wake::Idle);
                let rows = p.rows().iter().filter(|r| r[6] == 1.).collect::<Vec<_>>();
                assert_eq!(pose.len(), rows.len());
                for (q, r) in pose.iter().zip(rows) {
                    for k in 0..3 {
                        assert!((q[k] - r[k + 7]).abs() < 0.0001, "{ms} {q:?} {r:?}")
                    }
                }
            }
        }
    }
}
