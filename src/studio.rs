//! Sculta native humanoid pipeline. GPL-3.0-or-later. 2026-12-15.
use super::{align, arr, bytes, glb, index, joint_map, lookup, num, parse, save, text};
use serde_json::{json, Value as J};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};
#[path = "api.rs"]
mod api;
#[path = "bvh.rs"]
mod bvh;
#[path = "mesh.rs"]
mod mesh;
#[path = "motion.rs"]
mod motion;
#[path = "paint.rs"]
mod paint;
#[path = "rig.rs"]
mod rig;
#[allow(unused_imports)]
pub use api::{cli, schema, Studio};
type R<T> = Result<T, String>;
type V = [f32; 3];
type Q = [f32; 4];
const Z: V = [0.; 3];
const ID: Q = [0., 0., 0., 1.];
static MP: &[u8] = include_bytes!("../generated/mp.bin");
fn meta() -> &'static J {
    static CACHE: OnceLock<J> = OnceLock::new();
    CACHE.get_or_init(|| {
        serde_json::from_str(include_str!("../generated/mp.json")).expect("verified metadata")
    })
}
fn assets() -> &'static Vec<J> {
    static CACHE: OnceLock<Vec<J>> = OnceLock::new();
    CACHE.get_or_init(|| index().expect("verified assets"))
}
fn item(s: &str) -> R<&'static [u8]> {
    bytes(lookup(assets(), s)?)
}
fn val(j: &J, def: f32) -> f32 {
    j.as_f64().map_or(def, |v| v as f32)
}
fn number(j: &J, k: &str, def: f32, lo: f32, hi: f32) -> R<f32> {
    if j.get(k).is_none() {
        return Ok(def);
    }
    let n = val(&j[k], f32::NAN);
    if n.is_finite() && n >= lo && n <= hi {
        Ok(n)
    } else {
        Err(format!("{k} must be in [{lo}, {hi}]"))
    }
}
fn vector<const N: usize>(v: &J, d: [f32; N]) -> R<[f32; N]> {
    if v.is_null() {
        return Ok(d);
    }
    if v.as_array().map(Vec::len) != Some(N) {
        return Err(format!("expected {N} components"));
    }
    let a = std::array::from_fn(|i| val(&v[i], f32::NAN));
    if a.iter().any(|x| !x.is_finite()) {
        return Err("invalid vector".into());
    }
    Ok(a)
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V) -> f32 {
    dot(a, a).sqrt()
}
fn unit(a: V) -> V {
    mul(a, 1. / norm(a).max(1e-12))
}
fn bounds(v: &[V]) -> (V, V) {
    let (mut a, mut b) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for p in v {
        for i in 0..3 {
            a[i] = a[i].min(p[i]);
            b[i] = b[i].max(p[i]);
        }
    }
    (a, b)
}
fn qi(a: Q) -> Q {
    [-a[0], -a[1], -a[2], a[3]]
}
fn qnorm(a: Q) -> Q {
    let s = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    if s < 1e-10 {
        ID
    } else {
        a.map(|x| x / s)
    }
}
fn qm([x, y, z, w]: Q, [a, b, c, d]: Q) -> Q {
    qnorm([
        w * a + x * d + y * c - z * b,
        w * b - x * c + y * d + z * a,
        w * c + x * b - y * a + z * d,
        w * d - x * a - y * b - z * c,
    ])
}
fn qr(q: Q, p: V) -> V {
    let xyz = [q[0], q[1], q[2]];
    let t = mul(cross(xyz, p), 2.);
    add(p, add(mul(t, q[3]), cross(xyz, t)))
}
fn qs(a: Q, mut b: Q, t: f32) -> Q {
    let mut c = (0..4).map(|i| a[i] * b[i]).sum::<f32>();
    if c < 0. {
        b = b.map(|x| -x);
        c = -c;
    }
    let (l, r) = if c > 0.9995 {
        (1. - t, t)
    } else {
        let ang = c.acos();
        (
            ((1. - t) * ang).sin() / ang.sin(),
            (t * ang).sin() / ang.sin(),
        )
    };
    qnorm(std::array::from_fn(|i| a[i] * l + b[i] * r))
}
fn between(a: V, b: V) -> Q {
    let (a, b) = (unit(a), unit(b));
    let d = dot(a, b);
    let axis = if d < -0.99999 {
        unit(cross(
            a,
            if a[0].abs() < 0.9 {
                [1., 0., 0.]
            } else {
                [0., 1., 0.]
            },
        ))
    } else {
        cross(a, b)
    };
    qnorm([axis[0], axis[1], axis[2], 1. + d])
}
fn read_f32(b: &[u8], i: usize) -> f32 {
    f32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn read_u16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn read_u32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn fbytes<I: IntoIterator<Item = f32>>(it: I) -> Vec<u8> {
    it.into_iter().flat_map(|x| x.to_le_bytes()).collect()
}
fn input(file: &str, ext: &[&str], limit: u64, roots: &[PathBuf]) -> R<Vec<u8>> {
    verify_path(file, ext, roots)?;
    let m = std::fs::metadata(file).map_err(|e| e.to_string())?;
    if !m.is_file() || m.len() > limit {
        return Err("invalid file or input exceeds size limit".into());
    }
    std::fs::read(file).map_err(|e| e.to_string())
}
fn verify_path(file: &str, ext: &[&str], roots: &[PathBuf]) -> R<()> {
    if !Path::new(file)
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| ext.iter().any(|e| s.eq_ignore_ascii_case(e)))
    {
        return Err(format!("expected file type {ext:?}"));
    }
    sculta_core::fs_roots::check_inside_roots(roots, file, "character path")
        .map_err(|e| e.to_string())
}
#[derive(Clone, Copy, Debug, Default)]
struct Weight {
    j: [u16; 4],
    w: [f32; 4],
}
impl Weight {
    fn value(&self, j: usize) -> f32 {
        (0..4)
            .filter(|&i| self.j[i] as usize == j)
            .map(|i| self.w[i])
            .sum()
    }
    fn add(&self, v: &mut Vec<(usize, f32)>, factor: f32) {
        for k in 0..4 {
            if self.w[k] > 0. {
                let id = self.j[k] as usize;
                let val = self.w[k] * factor;
                if let Some(p) = v.iter_mut().find(|x| x.0 == id) {
                    p.1 += val
                } else {
                    v.push((id, val))
                }
            }
        }
    }
    fn from(mut v: Vec<(usize, f32)>) -> Self {
        v.retain(|e| e.1 > 0. && e.1.is_finite());
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.truncate(4);
        let s = v.iter().map(|p| p.1).sum::<f32>();
        let mut r = Self::default();
        if s <= 0. {
            r.w[0] = 1.;
            return r;
        }
        for (i, (j, w)) in v.into_iter().enumerate() {
            r.j[i] = j as u16;
            r.w[i] = w / s;
        }
        r
    }
}
#[derive(Clone)]
struct Piece {
    mesh: usize,
    primitive: usize,
    start: usize,
    count: usize,
    node: usize,
}
#[derive(Clone, Default)]
struct Actor {
    d: J,
    b: Vec<u8>,
    v: Vec<V>,
    tri: Vec<[usize; 3]>,
    parts: Vec<Piece>,
    orig: Vec<usize>,
    full: Vec<V>,
    weights: Vec<Weight>,
    label: String,
    profile: String,
    controls: J,
    clips: Vec<J>,
    painted: bool,
}
impl Actor {
    fn names(&self) -> Vec<String> {
        self.d["skins"][0]["joints"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_u64())
            .map(|n| text(&self.d["nodes"][n as usize], "name").to_owned())
            .collect()
    }
    fn desc(&self) -> J {
        let (a, b) = bounds(&self.v);
        json!({"source":self.label,"vertices":self.v.len(),"triangles":self.tri.len(),"bounds":[a,b],"height":b[1]-a[1],"rig":self.profile,"joints":self.names().len(),"weighted_vertices":self.weights.len(),"painted":self.painted,"controls":self.controls,"clips":self.clips.iter().map(|c|text(c,"name")).collect::<Vec<_>>(),"existing_animations":self.d["animations"].as_array().map_or(0,Vec::len)})
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
#[path = "web.rs"]
pub mod web;
