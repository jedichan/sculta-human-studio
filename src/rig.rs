use super::*;
pub(super) fn control_keys() -> Vec<String> {
    let mut v: Vec<String> = [
        "gender",
        "age",
        "muscle",
        "weight",
        "height",
        "proportions",
        "height_cm",
    ]
    .iter()
    .map(|x| x.to_string())
    .collect();
    v.extend(meta()["pairs"].as_object().expect("pairs").keys().cloned());
    v
}
fn delta(v: &mut [V], name: &str, f: f32, required: bool) -> R<()> {
    if f.abs() < 1e-7 {
        return Ok(());
    }
    let range = &meta()["targets"][name];
    if range.is_null() {
        return if required {
            Err(format!("unknown or empty target: {name}"))
        } else {
            Ok(())
        };
    }
    let i = num(&range[0])?;
    let n = num(&range[1])?;
    for p in MP[i..i + 8 * n].chunks_exact(8) {
        let k = read_u16(p, 0) as usize;
        for j in 0..3 {
            v[k][j] += f * (read_u16(p, 2 + j * 2) as i16 as f32) * 0.0001
        }
    }
    Ok(())
}
fn blend(x: f32) -> [(&'static str, f32); 2] {
    [
        (if x < 0. { "min" } else { "max" }, x.abs()),
        ("average", 1. - x.abs()),
    ]
}
fn region(key: &str) -> (usize, usize) {
    let j = &meta()[key];
    (
        j[0].as_u64().unwrap_or(0) as usize,
        j[1].as_u64().unwrap_or(0) as usize,
    )
}
pub(super) fn body(c: &J) -> R<Vec<V>> {
    let keys = control_keys();
    let obj = c.as_object().ok_or("controls must be an object")?;
    for k in obj.keys() {
        if !keys.contains(k) && k != "targets" {
            return Err(format!("unknown slider {k}"));
        }
    }
    let (i, n) = region("base");
    let mut v: Vec<V> = MP[i..i + 12 * n]
        .chunks_exact(12)
        .map(|r| [read_f32(r, 0), read_f32(r, 4), read_f32(r, 8)])
        .collect();
    let param = |k: &str| number(c, k, 0., -1., 1.);
    let g = (param("gender")? + 1.) * 0.5;
    let age = number(c, "age", 0., 0., 1.)?;
    let m = param("muscle")?;
    let w = param("weight")?;
    let h = param("height")?;
    let pr = param("proportions")?;
    for (s, sg) in [("female", 1. - g), ("male", g)] {
        for (a, ag) in [("young", 1. - age), ("old", age)] {
            let f = sg * ag;
            if f <= 0. {
                continue;
            }
            for prefix in ["african", "asian", "caucasian"] {
                delta(
                    &mut v,
                    &format!("macrodetails/{prefix}-{s}-{a}"),
                    f / 3.,
                    true,
                )?
            }
            for (ms, mf) in blend(m) {
                for (ws, wf) in blend(w) {
                    let name = format!("{s}-{a}-{ms}muscle-{ws}weight");
                    let x = f * mf * wf;
                    delta(&mut v, &format!("macrodetails/universal-{name}"), x, false)?;
                    delta(
                        &mut v,
                        &format!(
                            "macrodetails/height/{name}-{}height",
                            if h >= 0. { "max" } else { "min" }
                        ),
                        x * h.abs(),
                        true,
                    )?;
                    delta(
                        &mut v,
                        &format!(
                            "macrodetails/proportions/{name}-{}proportions",
                            if pr >= 0. { "ideal" } else { "uncommon" }
                        ),
                        x * pr.abs(),
                        true,
                    )?;
                }
            }
        }
    }
    for (k, q) in meta()["pairs"].as_object().expect("pairs") {
        let x = param(k)?;
        if x != 0. {
            for t in q[usize::from(x > 0.)].as_array().expect("pair") {
                delta(&mut v, t.as_str().unwrap_or(""), x.abs(), true)?
            }
        }
    }
    if let Some(tg) = c.get("targets") {
        let map = tg.as_object().ok_or("targets must be an object")?;
        if map.len() > 128 {
            return Err("too many targets".into());
        }
        for key in map.keys() {
            if meta()["targets"].get(key).is_none() {
                return Err(format!("unknown target {key}"));
            }
            delta(&mut v, key, number(tg, key, 0., -1., 1.)?, true)?;
        }
    }
    let (a, b) = bounds(&v[..13380]);
    let scale = if c.get("height_cm").is_some() {
        number(c, "height_cm", 170., 80., 260.)? * 0.01 / (b[1] - a[1])
    } else {
        1.
    };
    if !(0.25..5.).contains(&scale) {
        return Err("invalid height scale".into());
    }
    for p in &mut v {
        p[1] -= a[1];
        *p = mul(*p, scale)
    }
    Ok(v)
}
pub(super) fn shape(c: J) -> R<Actor> {
    let full = body(&c)?;
    let (p, n) = region("corners");
    let mut v = vec![];
    let mut uv = vec![];
    let mut orig = vec![];
    for r in MP[p..p + 12 * n].chunks_exact(12) {
        let ix = read_f32(r, 0) as usize;
        orig.push(ix);
        v.push(full[ix]);
        uv.push([read_f32(r, 4), read_f32(r, 8)]);
    }
    let (p, n) = region("faces");
    let tri = MP[p..p + 12 * n]
        .chunks_exact(12)
        .map(|r| {
            [
                read_u32(r, 0) as usize,
                read_u32(r, 4) as usize,
                read_u32(r, 8) as usize,
            ]
        })
        .collect();
    let mut a = mesh::base(v, tri, uv, orig, "mpfb")?;
    a.full = full;
    a.controls = c;
    Ok(a)
}
fn template(spec: &J, v: &[V]) -> R<(Vec<String>, Vec<V>, Vec<i64>, Vec<Weight>)> {
    let mut names = vec![];
    let mut point = vec![];
    let mut par = vec![];
    for j in arr(spec, "joints")? {
        names.push(j[0].as_str().ok_or("bone name")?.to_owned());
        par.push(j[1].as_i64().ok_or("parent")?);
        let list = j[2].as_array().ok_or("landmarks")?;
        let mut p = Z;
        for x in list {
            p = add(p, v[num(x)?])
        }
        point.push(mul(p, 1. / list.len() as f32));
    }
    let w = num(&spec["offset"])?;
    let weights = MP[w..w + 20 * 13380]
        .chunks_exact(20)
        .map(|b| Weight {
            j: std::array::from_fn(|k| b[k] as u16),
            w: std::array::from_fn(|k| read_f32(b, 4 + 4 * k)),
        })
        .collect();
    Ok((names, point, par, weights))
}
// Balanced spatial index for bounded four-neighbour skin transfers.
fn build(s: &mut [usize], v: &[V], axis: usize) {
    if s.len() < 2 {
        return;
    }
    let m = s.len() / 2;
    s.select_nth_unstable_by(m, |&i, &j| v[i][axis].total_cmp(&v[j][axis]));
    let (l, r) = s.split_at_mut(m);
    build(l, v, (axis + 1) % 3);
    build(&mut r[1..], v, (axis + 1) % 3)
}
fn nearest(s: &[usize], v: &[V], q: V, axis: usize, res: &mut [(f32, usize); 4]) {
    if s.is_empty() {
        return;
    }
    let m = s.len() / 2;
    let k = s[m];
    let d = sub(q, v[k]);
    let d2 = dot(d, d);
    if d2 < res[3].0 {
        res[3] = (d2, k);
        res.sort_by(|a, b| a.0.total_cmp(&b.0))
    }
    let (mut a, mut b) = (&s[..m], &s[m + 1..]);
    if d[axis] > 0. {
        std::mem::swap(&mut a, &mut b)
    }
    let n = (axis + 1) % 3;
    nearest(a, v, q, n, res);
    if d[axis] * d[axis] < res[3].0 {
        nearest(b, v, q, n, res)
    }
}
fn fit(
    target: &[V],
    mut src: Vec<V>,
    bones: &mut [V],
    names: &[String],
    w: &[Weight],
    pose: &str,
) -> R<(Vec<Weight>, f32)> {
    let (a, b) = bounds(target);
    let extent = sub(b, a);
    let h = extent[1];
    if h < 1e-5 || extent[0] / h < 0.12 || extent[0] / h > 1.8 || extent[2] / h > 1.2 {
        return Err("requires upright Y-up humanoid in A/T pose, facing +Z".into());
    }
    let tpose = match pose {
        "auto" | "" => extent[0] / h > 0.76,
        "a" | "A" => false,
        "t" | "T" => true,
        _ => return Err("pose must be auto, a or t".into()),
    };
    if tpose {
        let inf: Vec<(Vec<usize>, V, Q)> = ["l", "r"]
            .into_iter()
            .filter_map(|side| {
                let up = format!("upperarm_{side}");
                let hd = format!("hand_{side}");
                let s = bones[names.iter().position(|k| motion::canonical(k) == up)?];
                let end = bones[names.iter().position(|k| motion::canonical(k) == hd)?];
                let rot = between(sub(end, s), [s[0].signum(), 0., 0.]);
                let links = names
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| {
                        let n = motion::canonical(n);
                        n.ends_with(&format!("_{side}"))
                            && [
                                "upperarm",
                                "lowerarm",
                                "hand",
                                "thumb",
                                "index",
                                "middle",
                                "ring",
                                "pinky",
                                "palm",
                                "metacarpal",
                                "wrist",
                            ]
                            .iter()
                            .any(|k| n.starts_with(k))
                    })
                    .map(|(i, _)| i)
                    .collect();
                Some((links, s, rot))
            })
            .collect();
        for (ids, p, q) in inf {
            for (i, x) in src.iter_mut().enumerate() {
                let f: f32 = ids.iter().map(|&j| w[i].value(j)).sum();
                if f > 0. {
                    *x = add(*x, mul(sub(add(p, qr(q, sub(*x, p))), *x), f.min(1.)))
                }
            }
            for i in ids {
                bones[i] = add(p, qr(q, sub(bones[i], p)))
            }
        }
    }
    let (lo, hi) = bounds(&src);
    let e = sub(hi, lo);
    let sc = h / e[1];
    let x = (extent[0] / e[0]).clamp(sc * 0.65, sc * 1.4);
    let z = (extent[2] / e[2]).clamp(sc * 0.65, sc * 1.45);
    let c = mul(add(lo, hi), 0.5);
    let t = mul(add(a, b), 0.5);
    for p in src.iter_mut().chain(bones.iter_mut()) {
        let d = sub(*p, c);
        *p = add(t, [d[0] * x, d[1] * sc, d[2] * z])
    }
    let mut ids: Vec<usize> = (0..src.len()).collect();
    build(&mut ids, &src, 0);
    let mut sum = 0.;
    let mut weights = Vec::with_capacity(target.len());
    for &q in target {
        let mut picks = [(f32::INFINITY, 0); 4];
        nearest(&ids, &src, q, 0, &mut picks);
        sum += picks[0].0.sqrt();
        let mut z = vec![];
        for (d, i) in picks {
            w[i].add(&mut z, 1. / (d + 1e-12))
        }
        weights.push(Weight::from(z))
    }
    Ok((weights, sum / target.len() as f32 / h))
}
pub(super) fn bind(a: &mut Actor, opts: &J) -> R<J> {
    if !a.weights.is_empty() {
        return Err("already bound. Start with an unrigged mesh or reset the MPFB shape".into());
    }
    let key = opts["profile"].as_str().unwrap_or("game_engine");
    let spec = meta()["rigs"].get(key).ok_or(
        "choose game_engine, mixamo, mixamo_unity, default, cmu_mb or game_engine_with_breast",
    )?;
    let direct = !a.full.is_empty();
    let tmp;
    if !direct {
        tmp = body(&json!({}))?
    } else {
        tmp = vec![]
    }
    let (names, mut p, par, w) = template(spec, if direct { &a.full } else { &tmp })?;
    let (weights, error) = if direct {
        (a.orig.iter().map(|&i| w[i]).collect(), 0.)
    } else {
        fit(
            &a.v,
            tmp[..13380].to_vec(),
            &mut p,
            &names,
            &w,
            text(opts, "pose"),
        )?
    };
    if let Some(m) = opts.get("landmarks") {
        for (k, v) in m
            .as_object()
            .ok_or("landmarks must map joint names to [x,y,z]")?
        {
            let i = names
                .iter()
                .position(|x| x == k)
                .ok_or_else(|| format!("unknown joint {k}"))?;
            p[i] = vector(v, Z)?;
        }
    }
    let mut ibms = vec![];
    let mut indices = vec![];
    let scene = a.d["scene"].as_u64().unwrap_or(0) as usize;
    if scene >= arr(&a.d, "scenes")?.len() {
        return Err("missing default scene".into());
    }
    for i in 0..p.len() {
        let mut shift = p[i];
        if par[i] >= 0 {
            shift = sub(shift, p[par[i] as usize])
        }
        let ni = mesh::push(
            &mut a.d,
            "nodes",
            json!({"name":names[i],"translation":shift}),
        );
        if par[i] >= 0 {
            let k: usize = indices[par[i] as usize];
            mesh::push(&mut a.d["nodes"][k], "children", json!(ni));
        } else {
            mesh::push(&mut a.d["scenes"][scene], "nodes", json!(ni));
        }
        indices.push(ni);
        ibms.extend([
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -p[i][0], -p[i][1], -p[i][2], 1.,
        ]);
    }
    let inv = mesh::put(&mut a.d, &mut a.b, "MAT4", 5126, p.len(), &fbytes(ibms));
    a.d["skins"] =
        json!([{"name":key,"joints":indices,"skeleton":indices[0],"inverseBindMatrices":inv}]);
    a.profile = key.to_owned();
    a.weights = weights;
    Ok(
        json!({"rig":key,"joints":p.len(),"weighted_vertices":a.weights.len(),"method":if direct{"MPFB landmark + authored weights"}else{"A/T template fit + 4-neighbour transfer"},"mean_distance_over_height":error,"review_fit":!direct,"max_influences":4}),
    )
}
