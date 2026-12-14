// Minimal BVH reader. Preserve channel order and distinguish absolute Mocopi translations from BVH offsets.
use super::motion::{skeleton, Skeleton, Track};
use super::*;
struct Tokens<'a>(std::str::SplitWhitespace<'a>);
impl<'a> Tokens<'a> {
    fn next(&mut self) -> R<&'a str> {
        self.0.next().ok_or_else(|| "truncated BVH".into())
    }
    fn word(&mut self, s: &str) -> R<()> {
        let v = self.next()?;
        if v != s {
            return Err(format!("BVH expected {s}, got {v}"));
        }
        Ok(())
    }
    fn f(&mut self) -> R<f32> {
        self.next()?
            .parse::<f32>()
            .ok()
            .filter(|x| x.is_finite() && x.abs() < 1e8)
            .ok_or_else(|| "invalid BVH value".into())
    }
    fn count(&mut self) -> R<usize> {
        self.next()?.parse().map_err(|_| "invalid BVH count".into())
    }
    fn xyz(&mut self) -> R<V> {
        Ok([self.f()?, self.f()?, self.f()?])
    }
}
fn bone(
    t: &mut Tokens,
    ns: &mut Vec<J>,
    ch: &mut Vec<Vec<(usize, bool)>>,
    depth: usize,
) -> R<usize> {
    if depth > 96 || ns.len() > 512 {
        return Err("BVH skeleton too large".into());
    }
    let name = t.next()?;
    let i = ns.len();
    t.word("{")?;
    t.word("OFFSET")?;
    let v = t.xyz()?;
    ns.push(json!({"name":name,"translation":v}));
    t.word("CHANNELS")?;
    let count = t.count()?;
    if count > 6 {
        return Err("only position and rotation BVH channels supported".into());
    }
    let mut keys = vec![];
    for _ in 0..count {
        let word = t.next()?;
        let axis = match word.as_bytes().first() {
            Some(b'X') => 0,
            Some(b'Y') => 1,
            Some(b'Z') => 2,
            _ => return Err("invalid channel axis".into()),
        };
        let rot = word.ends_with("rotation");
        if !rot && !word.ends_with("position") {
            return Err("expected rotation or position".into());
        }
        keys.push((axis, rot))
    }
    ch.push(keys);
    loop {
        match t.next()? {
            "JOINT" => {
                let j = bone(t, ns, ch, depth + 1)?;
                mesh::push(&mut ns[i], "children", json!(j));
            }
            "End" => {
                t.word("Site")?;
                t.word("{")?;
                t.word("OFFSET")?;
                t.xyz()?;
                t.word("}")?;
            }
            "}" => break,
            _ => return Err("unexpected BVH node".into()),
        }
    }
    Ok(i)
}
pub(super) fn decode(bytes: &[u8]) -> R<(Skeleton, Vec<Track>, f32)> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| "BVH must be UTF-8")?
        .trim_start_matches('\u{feff}');
    let mut t = Tokens(text.split_whitespace());
    t.word("HIERARCHY")?;
    t.word("ROOT")?;
    let (mut nodes, mut channels) = (vec![], vec![]);
    bone(&mut t, &mut nodes, &mut channels, 0)?;
    t.word("MOTION")?;
    t.word("Frames:")?;
    let n = t.count()?;
    t.word("Frame")?;
    t.word("Time:")?;
    let dt = t.f()?;
    if n == 0 || n > 100000 || n * nodes.len() > 1500000 || dt <= 0. {
        return Err("BVH outside supported limits".into());
    }
    let mocopi = nodes.iter().any(|a| a["name"] == "torso_7");
    let s = skeleton(&json!({"nodes":nodes}))?;
    let times: Vec<f32> = (0..n).map(|i| i as f32 * dt).collect();
    let track = |node: usize, rot: bool| Track {
        node,
        rot,
        t: times.clone(),
        r: vec![],
        v: vec![],
        step: false,
    };
    let mut tracks = vec![];
    for (i, c) in channels.iter().enumerate() {
        if c.iter().any(|x| x.1) {
            tracks.push(track(i, true))
        }
        if i == 0 && c.iter().any(|x| !x.1) {
            tracks.push(track(i, false))
        }
    }
    for _ in 0..n {
        let mut k = 0;
        for (i, c) in channels.iter().enumerate() {
            let mut q = ID;
            let mut p = if mocopi { Z } else { s.p[i] };
            for &(axis, rot) in c {
                let f = t.f()?;
                if rot {
                    let (sn, cs) = (0.5 * f.to_radians()).sin_cos();
                    let mut r = [0., 0., 0., cs];
                    r[axis] = sn;
                    q = qm(q, r)
                } else {
                    p[axis] += f
                }
            }
            if c.iter().any(|x| x.1) {
                tracks[k].r.push(q);
                k += 1
            }
            if i == 0 && c.iter().any(|x| !x.1) {
                tracks[k].v.push(p);
                k += 1
            }
        }
    }
    if tracks.is_empty() {
        return Err("empty BVH".into());
    }
    Ok((s, tracks, (n - 1) as f32 * dt))
}
