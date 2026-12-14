use super::*;
use mesh::{push, put, reader};
#[derive(Clone)]
pub(super) struct Skeleton {
    parent: Vec<Option<usize>>,
    order: Vec<usize>,
    pub(super) p: Vec<V>,
    q: Vec<Q>,
    scale: Vec<f32>,
    pub(super) world: Vec<V>,
    rot: Vec<Q>,
    size: Vec<f32>,
    names: Vec<String>,
    joints: Vec<usize>,
}
fn solve(s: &mut Skeleton) {
    for &i in &s.order {
        if let Some(p) = s.parent[i] {
            s.world[i] = add(s.world[p], qr(s.rot[p], mul(s.p[i], s.size[p])));
            s.rot[i] = qm(s.rot[p], s.q[i]);
            s.size[i] = s.size[p] * s.scale[i];
        } else {
            s.world[i] = s.p[i];
            s.rot[i] = s.q[i];
            s.size[i] = s.scale[i];
        }
    }
}
pub(super) fn skeleton(d: &J) -> R<Skeleton> {
    let nodes = arr(d, "nodes")?;
    let n = nodes.len();
    if n == 0 || n > 4096 {
        return Err("expected 1..4096 TRS nodes".into());
    }
    let mut s = Skeleton {
        parent: vec![None; n],
        p: vec![Z; n],
        q: vec![ID; n],
        scale: vec![1.; n],
        world: vec![Z; n],
        rot: vec![ID; n],
        size: vec![1.; n],
        order: vec![],
        names: vec![],
        joints: vec![],
    };
    for (i, nd) in nodes.iter().enumerate() {
        if nd.get("matrix").is_some() {
            return Err("bake matrices to TRS before retargeting".into());
        }
        s.p[i] = vector(&nd["translation"], Z)?;
        s.q[i] = qnorm(vector(&nd["rotation"], ID)?);
        s.names.push(text(nd, "name").to_owned());
        let scale = vector(&nd["scale"], [1.; 3])?;
        if scale[0] <= 0. || scale.iter().any(|x| (x - scale[0]).abs() > 1e-4) {
            return Err("apply non-uniform node scale first".into());
        }
        s.scale[i] = scale[0];
        for j in nd["children"].as_array().into_iter().flatten() {
            let j = num(j)?;
            if j >= n || s.parent[j].replace(i).is_some() {
                return Err("bad node hierarchy".into());
            }
        }
    }
    s.order = (0..n).filter(|&i| s.parent[i].is_none()).collect();
    let mut k = 0;
    while k < s.order.len() {
        let i = s.order[k];
        k += 1;
        for child in nodes[i]["children"].as_array().into_iter().flatten() {
            s.order.push(num(child)?);
        }
    }
    if s.order.len() != n {
        return Err("cycle in hierarchy".into());
    }
    if let Some(a) = d["skins"][0]["joints"].as_array() {
        for v in a {
            let i = num(v)?;
            if i >= n {
                return Err("bad joint index".into());
            }
            s.joints.push(i)
        }
    } else {
        s.joints = (0..n).filter(|&i| !s.names[i].is_empty()).collect()
    }
    if s.joints.is_empty() || s.joints.len() > 1024 {
        return Err("expected named skeleton with at most 1024 joints".into());
    }
    solve(&mut s);
    if s.size
        .iter()
        .any(|x| !x.is_finite() || *x <= 1e-10 || *x > 1e7)
    {
        return Err("invalid world scale".into());
    }
    Ok(s)
}
pub(super) fn canonical(name: &str) -> String {
    let lower = name
        .rsplit([':', '|'])
        .next()
        .unwrap_or(name)
        .to_ascii_lowercase();
    let x = lower.trim_start_matches("mixamorig");
    let is_mpfb = matches!(
        x,
        "root"
            | "spine01"
            | "spine02"
            | "spine03"
            | "spine04"
            | "spine05"
            | "neck01"
            | "neck02"
            | "neck03"
    );
    if is_mpfb {
        return match x {
            "spine01" => "spine_03",
            "spine03" => "spine_02",
            "spine04" => "spine_01",
            "neck01" => "neck_01",
            _ => x,
        }
        .into();
    }
    match x {
        "hips" => return "pelvis".into(),
        "spine" => return "spine_01".into(),
        "spine1" => return "spine_02".into(),
        "spine2" => return "spine_03".into(),
        "neck" => return "neck_01".into(),
        _ => {}
    }
    let (base, side) = if let Some(n) = x.strip_prefix("left") {
        (n, "l")
    } else if let Some(n) = x.strip_prefix("right") {
        (n, "r")
    } else if let Some(n) = x.strip_suffix(".l") {
        (n, "l")
    } else if let Some(n) = x.strip_suffix(".r") {
        (n, "r")
    } else {
        return x.into();
    };
    let id = match base {
        "shoulder" | "clavicle" => "clavicle",
        "arm" | "upperarm01" => "upperarm",
        "forearm" | "lowerarm01" => "lowerarm",
        "hand" | "wrist" => "hand",
        "upleg" | "upperleg01" => "thigh",
        "leg" | "lowerleg01" => "calf",
        "foot" => "foot",
        "toebase" | "toe1-1" => "ball",
        _ => base,
    };
    for (k, word) in ["thumb", "index", "middle", "ring", "pinky"]
        .iter()
        .enumerate()
    {
        for ct in 1..=3 {
            if base == format!("hand{word}{ct}") || base == format!("finger{}-{ct}", k + 1) {
                return format!("{word}_0{ct}_{side}");
            }
        }
    }
    format!("{id}_{side}")
}
fn canon(s: &Skeleton, i: usize) -> String {
    let n = &s.names[i];
    if s.names.iter().any(|a| a == "torso_7") {
        let id = match n.as_str() {
            "root" => "pelvis",
            "torso_2" => "spine_01",
            "torso_4" => "spine_02",
            "torso_7" => "spine_03",
            "neck_1" => "neck_01",
            "l_shoulder" => "clavicle_l",
            "r_shoulder" => "clavicle_r",
            "l_up_arm" => "upperarm_l",
            "r_up_arm" => "upperarm_r",
            "l_low_arm" => "lowerarm_l",
            "r_low_arm" => "lowerarm_r",
            "l_hand" => "hand_l",
            "r_hand" => "hand_r",
            "l_up_leg" => "thigh_l",
            "r_up_leg" => "thigh_r",
            "l_low_leg" => "calf_l",
            "r_low_leg" => "calf_r",
            "l_foot" => "foot_l",
            "r_foot" => "foot_r",
            "l_toes" => "ball_l",
            "r_toes" => "ball_r",
            other => other,
        };
        return id.into();
    }
    if n == "root" && s.names.iter().any(|k| k == "spine05") {
        return "pelvis".into();
    }
    if n == "Spine1" && s.names.iter().any(|k| k == "LowerBack") {
        return "spine_03".into();
    }
    if n == "LowerBack" {
        return "spine_01".into();
    }
    if n == "Spine" && s.names.iter().any(|k| k == "LowerBack") {
        return "spine_02".into();
    }
    canonical(n)
}
pub(super) struct Track {
    pub node: usize,
    pub rot: bool,
    pub t: Vec<f32>,
    pub r: Vec<Q>,
    pub v: Vec<V>,
    pub step: bool,
}
impl Track {
    fn sample(&self, s: &mut Skeleton, x: f32) {
        let i = self.t.partition_point(|v| *v <= x).saturating_sub(1);
        let k = (i + 1).min(self.t.len() - 1);
        let t = if self.step || i == k {
            0.
        } else {
            ((x - self.t[i]) / (self.t[k] - self.t[i])).clamp(0., 1.)
        };
        if self.rot {
            s.q[self.node] = qs(self.r[i], self.r[k], t)
        } else {
            s.p[self.node] = add(mul(self.v[i], 1. - t), mul(self.v[k], t))
        }
    }
}
fn get_tracks(d: &J, b: &[u8], anim: &J, n: usize) -> R<(Vec<Track>, f32)> {
    let mut tracks = vec![];
    let mut duration: f32 = 0.;
    let mut total = 0;
    for c in arr(anim, "channels")? {
        let target = &c["target"];
        let path = text(target, "path");
        if path != "rotation" && path != "translation" && path != "scale" {
            continue;
        }
        let ni = num(&target["node"])?;
        if ni >= n {
            return Err("track node out of bounds".into());
        }
        let sampler = &anim["samplers"][num(&c["sampler"])?];
        let interp = text(sampler, "interpolation");
        if !matches!(interp, "" | "LINEAR" | "STEP") {
            return Err("bake cubic curves to LINEAR before importing".into());
        }
        let t = reader(d, b, &sampler["input"], "SCALAR")?;
        let rot = path == "rotation";
        let out = reader(d, b, &sampler["output"], if rot { "VEC4" } else { "VEC3" })?;
        total += t.n;
        if t.n != out.n || total > 3000000 || tracks.len() > 8192 {
            return Err("invalid/oversized track".into());
        }
        let mut tr = Track {
            node: ni,
            rot,
            t: vec![],
            r: vec![],
            v: vec![],
            step: interp == "STEP",
        };
        for i in 0..t.n {
            let val = t.get(i, 0);
            if !val.is_finite() || val < 0. || tr.t.last().is_some_and(|v| val <= *v) {
                return Err("invalid key times".into());
            }
            tr.t.push(val);
            duration = duration.max(val);
            if rot {
                let q: Q = out.row(i);
                if q.iter().any(|x| !x.is_finite()) {
                    return Err("nonfinite key".into());
                }
                tr.r.push(qnorm(q))
            } else {
                let p: V = out.row(i);
                if p.iter().any(|x| !x.is_finite()) {
                    return Err("nonfinite key".into());
                }
                if path == "scale" {
                    let sc = vector(&d["nodes"][ni]["scale"], [1.; 3])?;
                    if norm(sub(p, sc)) > 0.002 {
                        return Err("animated scale is unsupported".into());
                    }
                }
                tr.v.push(p)
            }
        }
        if path != "scale" {
            tracks.push(tr)
        }
    }
    if tracks.is_empty() {
        return Err("no joint tracks".into());
    }
    Ok((tracks, duration))
}
fn next(name: &str) -> Option<String> {
    for (u, v) in [
        ("upperarm", "lowerarm"),
        ("lowerarm", "hand"),
        ("thigh", "calf"),
        ("calf", "foot"),
        ("foot", "ball"),
        ("clavicle", "upperarm"),
    ] {
        if let Some(s) = name.strip_prefix(u) {
            if s == "_l" || s == "_r" {
                return Some(format!("{v}{s}"));
            }
        }
    }
    None
}
fn emit(
    d: &mut J,
    b: &mut Vec<u8>,
    clip: &mut J,
    idx: usize,
    node: usize,
    key: &str,
    frames: usize,
    values: Vec<u8>,
) {
    let out = put(
        d,
        b,
        if key == "rotation" { "VEC4" } else { "VEC3" },
        5126,
        frames,
        &values,
    );
    let s = push(
        clip,
        "samplers",
        json!({"input":idx,"output":out,"interpolation":"LINEAR"}),
    );
    push(
        clip,
        "channels",
        json!({"sampler":s,"target":{"node":node,"path":key}}),
    );
}
pub(super) fn retarget(a: &mut Actor, req: &J, roots: &[PathBuf]) -> R<J> {
    if a.weights.is_empty() {
        return Err("bind or open a skinned model first".into());
    }
    if a.clips.len() >= 32 {
        return Err("up to 32 clips per session".into());
    }
    let id = text(req, "clip");
    let path = text(req, "path");
    if id.is_empty() == path.is_empty() {
        return Err("provide one of clip or path".into());
    }
    let ext;
    let bytes = if path.is_empty() {
        let kind = lookup(assets(), id)?;
        if text(kind, "kind") != "动作" && !text(kind, "file").ends_with(".bvh") {
            return Err("select GLB motion or BVH".into());
        }
        item(id)?
    } else {
        ext = input(path, &["glb", "bvh"], 64 * 1024 * 1024, roots)?;
        &ext
    };
    let ci = if req.get("animation").is_some() {
        num(&req["animation"])?
    } else {
        0
    };
    let (src, tracks, duration, default_name) = if bytes.starts_with(b"glTF") {
        let (d, b) = parse(bytes)?;
        let anim = arr(&d, "animations")?
            .get(ci)
            .ok_or("source animation index not found")?;
        let src = skeleton(&d)?;
        let (tr, dur) = get_tracks(&d, b, anim, src.p.len())?;
        (src, tr, dur, text(anim, "name").to_owned())
    } else {
        if ci != 0 {
            return Err("BVH has one take".into());
        }
        let (src, tr, dur) = bvh::decode(bytes)?;
        (
            src,
            tr,
            dur,
            if id.is_empty() {
                Path::new(path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("bvh")
                    .to_owned()
            } else {
                id.to_owned()
            },
        )
    };
    let mut name = text(req, "name").to_owned();
    if name.is_empty() {
        name = default_name;
        if name.is_empty() {
            name = format!("take-{}", ci + 1)
        }
    }
    if a.d["animations"]
        .as_array()
        .is_some_and(|l| l.iter().any(|m| text(m, "name") == name))
    {
        return Err("clip name already exists, supply another name".into());
    }
    let rest = skeleton(&a.d)?;
    let mut source: HashMap<String, usize> = HashMap::new();
    let mut targets = HashMap::new();
    for &i in &src.joints {
        source.insert(canon(&src, i), i);
    }
    for &i in &rest.joints {
        targets.insert(canon(&rest, i), i);
    }
    let mut map = BTreeMap::<usize, usize>::new();
    for (k, &i) in &targets {
        if let Some(&j) = source.get(k) {
            map.insert(i, j);
        }
    }
    if let Some(raw) = req.get("map") {
        for (from, to) in raw.as_object().ok_or("map needs source:target pairs")? {
            let j = src
                .joints
                .iter()
                .copied()
                .find(|&i| &src.names[i] == from)
                .ok_or_else(|| format!("unknown source joint {from}"))?;
            let i = rest
                .joints
                .iter()
                .copied()
                .find(|&i| to.as_str() == Some(rest.names[i].as_str()))
                .ok_or("unknown target joint")?;
            map.insert(i, j);
        }
    }
    if map.len() < 3 {
        return Err("fewer than 3 matching joints, supply explicit name map".into());
    }

    if !tracks.iter().any(|t| map.values().any(|&j| j == t.node)) {
        return Err("no animated matching joint".into());
    }
    let fps = number(req, "fps", 24., 1., 120.)?;
    let frames = (duration * fps)
        .round()
        .max(if duration > 0. { 1. } else { 0. }) as usize;
    if frames > 14400 || frames.saturating_mul(src.p.len() + rest.p.len() + tracks.len()) > 24000000
    {
        return Err("resample budget exceeded".into());
    }
    let times: Vec<f32> = (0..=frames)
        .map(|k| k as f32 * duration / frames.max(1) as f32)
        .collect();
    let frames = times.len();
    let mode = req["root_motion"].as_str().unwrap_or("scaled");
    if !matches!(mode, "scaled" | "in_place" | "none") {
        return Err("root_motion must be scaled, in_place or none".into());
    }
    let leg = |s: &Skeleton, m: &HashMap<String, usize>| -> Option<f32> {
        Some(norm(sub(
            s.world[*m.get("pelvis")?],
            s.world[*m.get("foot_l")?],
        )))
    };
    let sc = match (leg(&src, &source), leg(&rest, &targets)) {
        (Some(h), Some(k)) if h > 1e-6 && k > 1e-6 => k / h,
        _ => 1.,
    };
    let scale = number(req, "scale", sc, 0.00001, 100000.)?;
    let mut correction = vec![ID; rest.p.len()];
    let align = req["align_rest"].as_bool().unwrap_or(true);
    if align {
        for (&i, &j) in &map {
            let key = canon(&rest, i);
            if let Some(next) = next(&key) {
                if let (Some(&ti), Some(&sj)) = (targets.get(&next), source.get(&next)) {
                    correction[i] = between(
                        sub(rest.world[ti], rest.world[i]),
                        sub(src.world[sj], src.world[j]),
                    )
                }
            }
        }
        for &i in &rest.order {
            let key = canon(&rest, i);
            if key.starts_with("hand_")
                || ["thumb_", "middle_", "index_", "pinky_", "ring_", "ball_"]
                    .iter()
                    .any(|x| key.starts_with(x))
            {
                let p = if key.starts_with("ball_") {
                    "foot"
                } else {
                    "lowerarm"
                };
                if let Some(&z) = targets.get(&format!("{p}_{}", key.chars().last().unwrap_or(' ')))
                {
                    correction[i] = correction[z];
                }
            }
        }
    }
    let mut sampled = src.clone();
    let mut angles = vec![Vec::<Q>::new(); rest.p.len()];
    let mut moves = vec![Vec::<V>::new(); rest.p.len()];
    for &t in &times {
        for tr in &tracks {
            tr.sample(&mut sampled, t)
        }
        solve(&mut sampled);
        let mut orientations = rest.rot.clone();
        let mut origins = rest.world.clone();
        for &i in &rest.order {
            let (pq, pp, ps) = rest.parent[i]
                .map(|k| (orientations[k], origins[k], rest.size[k]))
                .unwrap_or((ID, Z, 1.));
            let mut pos = rest.p[i];
            if let Some(&j) = map.get(&i) {
                let diff = qm(sampled.rot[j], qi(src.rot[j]));
                orientations[i] = qm(diff, qm(correction[i], rest.rot[i]));
                let mut local = qm(qi(pq), orientations[i]);
                if let Some(prev) = angles[i].last() {
                    if (0..4).map(|k| prev[k] * local[k]).sum::<f32>() < 0. {
                        local = local.map(|x| -x)
                    }
                }
                angles[i].push(local);
                if mode != "none"
                    && (targets.get("pelvis") == Some(&i) || targets.get("root") == Some(&i))
                {
                    let delta = mul(sub(sampled.world[j], src.world[j]), scale);
                    let dest = add(rest.world[i], delta);
                    pos = mul(qr(qi(pq), sub(dest, pp)), 1. / ps);
                    if mode == "in_place" {
                        let intended = add(pp, qr(pq, mul(rest.p[i], ps)));
                        pos = mul(
                            qr(qi(pq), sub([intended[0], dest[1], intended[2]], pp)),
                            1. / ps,
                        )
                    }
                    moves[i].push(pos)
                }
            } else {
                orientations[i] = qm(pq, rest.q[i])
            }
            origins[i] = add(pp, qr(pq, mul(pos, ps)))
        }
    }
    let unmapped: Vec<_> = rest
        .joints
        .iter()
        .filter(|i| !map.contains_key(i))
        .map(|&i| rest.names[i].as_str())
        .collect();
    let summary = json!({"name":name,"read_channels":tracks.len(),"matched":map.len(),"source_joints":src.joints.len(),"target_joints":rest.joints.len(),"unmapped":unmapped.len(),"unmapped_sample":unmapped.iter().take(10).collect::<Vec<_>>(),"frames":frames,"duration":duration,"scale":scale,"root_motion":mode,"aligned":align});
    if req["dry_run"].as_bool() == Some(true) {
        return Ok(summary);
    }
    let (d, b) = (&mut a.d, &mut a.b);
    let mut clip = json!({"name":name});
    let ix = put(d, b, "SCALAR", 5126, frames, &fbytes(times));
    d["accessors"][ix]["min"] = json!([0.]);
    d["accessors"][ix]["max"] = json!([duration]);
    for &i in map.keys() {
        if angles[i]
            .iter()
            .flatten()
            .chain(moves[i].iter().flatten())
            .any(|x| !x.is_finite())
        {
            return Err("non-finite motion".into());
        }
        emit(
            d,
            b,
            &mut clip,
            ix,
            i,
            "rotation",
            frames,
            fbytes(angles[i].iter().flatten().copied()),
        );
        if !moves[i].is_empty() {
            emit(
                d,
                b,
                &mut clip,
                ix,
                i,
                "translation",
                frames,
                fbytes(moves[i].iter().flatten().copied()),
            )
        }
    }
    push(d, "animations", clip);
    a.clips.push(summary.clone());
    Ok(summary)
}
