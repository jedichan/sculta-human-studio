use super::*;
pub(super) fn push(d: &mut J, k: &str, x: J) -> usize {
    if !d[k].is_array() {
        d[k] = json!([]);
    }
    let list = d[k].as_array_mut().expect("array");
    let n = list.len();
    list.push(x);
    n
}
pub(super) fn put(
    d: &mut J,
    b: &mut Vec<u8>,
    ty: &str,
    comp: usize,
    n: usize,
    payload: &[u8],
) -> usize {
    align(b, 0);
    let off = b.len();
    b.extend_from_slice(payload);
    let idx = push(
        d,
        "bufferViews",
        json!({"buffer":0,"byteOffset":off,"byteLength":payload.len()}),
    );
    push(
        d,
        "accessors",
        json!({"bufferView":idx,"componentType":comp,"count":n,"type":ty}),
    )
}
pub(super) struct Reader<'a> {
    data: &'a [u8],
    pub n: usize,
    stride: usize,
    comp: usize,
    size: usize,
    normalized: bool,
}
impl<'a> Reader<'a> {
    pub fn get(&self, i: usize, k: usize) -> f32 {
        let o = i * self.stride + k * self.size;
        match self.comp {
            5126 => read_f32(self.data, o),
            5125 => read_u32(self.data, o) as f32,
            5123 => read_u16(self.data, o) as f32 / if self.normalized { 65535. } else { 1. },
            5122 => (read_u16(self.data, o) as i16 as f32
                / if self.normalized { 32767. } else { 1. })
            .max(if self.normalized { -1. } else { -32768. }),
            5120 => (self.data[o] as i8 as f32 / if self.normalized { 127. } else { 1. })
                .max(if self.normalized { -1. } else { -128. }),
            _ => self.data[o] as f32 / if self.normalized { 255. } else { 1. },
        }
    }
    pub fn row<const N: usize>(&self, i: usize) -> [f32; N] {
        std::array::from_fn(|k| self.get(i, k))
    }
}
pub(super) fn reader<'a>(d: &J, b: &'a [u8], index: &J, ty: &str) -> R<Reader<'a>> {
    let a = &d["accessors"][num(index)?];
    if text(a, "type") != ty || a.get("sparse").is_some() {
        return Err(format!("expected dense {ty}"));
    }
    let v = &d["bufferViews"][num(&a["bufferView"])?];
    let comp = num(&a["componentType"])?;
    let size = match comp {
        5120 | 5121 => 1,
        5122 | 5123 => 2,
        5125 | 5126 => 4,
        _ => return Err("unsupported component".into()),
    };
    let width = size
        * match ty {
            "VEC4" => 4,
            "VEC3" => 3,
            "VEC2" => 2,
            "MAT4" => 16,
            _ => 1,
        };
    let stride = v["byteStride"].as_u64().unwrap_or(width as u64) as usize;
    let n = num(&a["count"])?;
    let start = v["byteOffset"].as_u64().unwrap_or(0) as usize;
    let off = a["byteOffset"].as_u64().unwrap_or(0) as usize;
    let len = num(&v["byteLength"])?;
    if n == 0
        || n > 3000000
        || stride < width
        || stride > 512
        || off.saturating_add((n - 1) * stride + width) > len
        || start.saturating_add(len) > b.len()
    {
        return Err("invalid accessor bounds".into());
    }
    Ok(Reader {
        data: &b[start + off..start + len],
        n,
        stride,
        comp,
        size,
        normalized: a["normalized"].as_bool().unwrap_or(false),
    })
}
pub(super) fn base(
    v: Vec<V>,
    tri: Vec<[usize; 3]>,
    uv: Vec<[f32; 2]>,
    orig: Vec<usize>,
    label: &str,
) -> R<Actor> {
    let n = v.len();
    if n == 0
        || tri.is_empty()
        || n > 350000
        || tri.len() > 600000
        || v.iter().flatten().any(|x| !x.is_finite() || x.abs() > 1e6)
    {
        return Err("invalid or oversized mesh".into());
    }
    let mut d = json!({"asset":{"version":"2.0","generator":"Sculta Human Studio"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"name":"Human","mesh":0}],"buffers":[{}],"materials":[{"name":"Neutral","pbrMetallicRoughness":{"baseColorFactor":[0.58,0.65,0.70,1.0],"metallicFactor":0,"roughnessFactor":0.77}}]});
    let mut b = Vec::new();
    let ps = put(
        &mut d,
        &mut b,
        "VEC3",
        5126,
        n,
        &fbytes(v.iter().flatten().copied()),
    );
    let (lo, hi) = bounds(&v);
    d["accessors"][ps]["min"] = json!(lo);
    d["accessors"][ps]["max"] = json!(hi);
    let mut normals = vec![Z; n];
    for &[i, j, k] in &tri {
        let nn = cross(sub(v[j], v[i]), sub(v[k], v[i]));
        for m in [i, j, k] {
            normals[orig[m]] = add(normals[orig[m]], nn)
        }
    }
    let normals: Vec<V> = orig
        .iter()
        .map(|&i| {
            if norm(normals[i]) < 1e-12 {
                [0., 1., 0.]
            } else {
                unit(normals[i])
            }
        })
        .collect();
    let ns = put(
        &mut d,
        &mut b,
        "VEC3",
        5126,
        n,
        &fbytes(normals.into_iter().flatten()),
    );
    let ix = put(
        &mut d,
        &mut b,
        "SCALAR",
        5125,
        tri.len() * 3,
        &tri.iter()
            .flatten()
            .flat_map(|&x| (x as u32).to_le_bytes())
            .collect::<Vec<u8>>(),
    );
    let mut att = json!({"POSITION":ps,"NORMAL":ns});
    if uv.len() == n {
        att["TEXCOORD_0"] = json!(put(
            &mut d,
            &mut b,
            "VEC2",
            5126,
            n,
            &fbytes(uv.into_iter().flatten())
        ));
    }
    d["meshes"] = json!([{"primitives":[{"attributes":att,"indices":ix,"mode":4,"material":0}]}]);
    Ok(Actor {
        d,
        b,
        v,
        tri,
        orig,
        label: label.into(),
        parts: vec![Piece {
            mesh: 0,
            primitive: 0,
            start: 0,
            count: n,
            node: 0,
        }],
        ..Default::default()
    })
}
pub(super) fn obj(bytes: &[u8], label: &str, axis: &str) -> R<Actor> {
    let g = sculta_core::import::read_obj_bytes(bytes)?;
    let v: Vec<V> = g
        .verts
        .iter()
        .map(|p| {
            let [x, y, z] = [p.x as f32, p.y as f32, p.z as f32];
            if axis == "z" {
                [x, z, -y]
            } else {
                [x, y, z]
            }
        })
        .collect();
    let mut tri = vec![];
    for f in g.faces {
        for i in 2..f.verts.len() {
            tri.push([
                f.verts[0] as usize,
                f.verts[i - 1] as usize,
                f.verts[i] as usize,
            ]);
        }
    }
    let n = v.len();
    base(v, tri, vec![], (0..n).collect(), label)
}
pub(super) fn load(blob: &[u8], label: &str) -> R<Actor> {
    let (d, b) = parse(blob)?;
    if d["images"]
        .as_array()
        .is_some_and(|im| im.iter().any(|v| v.get("uri").is_some()))
    {
        return Err("use self-contained GLB with embedded images".into());
    }
    let skins = d["skins"].as_array().map_or(0, Vec::len);
    if skins > 1 {
        return Err("one skin per character is supported".into());
    }
    let nj = if skins > 0 {
        arr(&d["skins"][0], "joints")?.len()
    } else {
        0
    };
    if nj > 1024 {
        return Err("too many joints".into());
    }
    let mut actor = Actor {
        label: label.into(),
        profile: if nj > 0 {
            "existing".into()
        } else {
            String::new()
        },
        ..Default::default()
    };
    let mut seen = HashSet::new();
    for (node, nd) in arr(&d, "nodes")?.iter().enumerate() {
        if nd.get("mesh").is_none() {
            continue;
        }
        let mi = num(&nd["mesh"])?;
        if !seen.insert(mi) {
            return Err("shared mesh instances need baking first".into());
        }
        if nj > 0 && nd["skin"].as_u64() != Some(0) {
            return Err("expected all meshes bound to one skin".into());
        }
        if nj == 0 {
            let mut a = node;
            let nodes = arr(&d, "nodes")?;
            for depth in 0..=nodes.len().min(128) {
                let nd = &nodes[a];
                if nd.get("matrix").is_some()
                    || vector(&nd["translation"], Z)? != Z
                    || vector(&nd["rotation"], ID)? != ID
                    || vector(&nd["scale"], [1.; 3])? != [1.; 3]
                {
                    return Err("apply transforms on unskinned GLB before fitting".into());
                }
                if let Some(k) = nodes.iter().position(|n| {
                    n["children"]
                        .as_array()
                        .is_some_and(|l| l.iter().any(|v| v.as_u64() == Some(a as u64)))
                }) {
                    a = k
                } else {
                    break;
                }
                if depth == nodes.len().min(128) {
                    return Err("invalid node hierarchy".into());
                }
            }
        }
        for (pi, pr) in arr(&d["meshes"][mi], "primitives")?.iter().enumerate() {
            if pr["mode"].as_u64().unwrap_or(4) != 4 {
                return Err("triangles required".into());
            }
            let att = &pr["attributes"];
            let p = reader(&d, b, &att["POSITION"], "VEC3")?;
            let start = actor.v.len();
            if start + p.n > 350000 {
                return Err("mesh over 350k vertices".into());
            }
            for i in 0..p.n {
                let pt = p.row(i);
                if pt.iter().any(|x| !x.is_finite() || x.abs() > 1e6) {
                    return Err("invalid position".into());
                }
                actor.v.push(pt);
                actor.orig.push(start + i)
            }
            if nj > 0 {
                if att.get("WEIGHTS_1").is_some() {
                    return Err("only four influences per vertex supported".into());
                }
                let jr = reader(&d, b, &att["JOINTS_0"], "VEC4")?;
                let wr = reader(&d, b, &att["WEIGHTS_0"], "VEC4")?;
                if jr.n != p.n || wr.n != p.n {
                    return Err("skin vertex count mismatch".into());
                }
                for i in 0..p.n {
                    let mut row = vec![];
                    for j in 0..4 {
                        let id = jr.get(i, j) as usize;
                        let w = wr.get(i, j);
                        if id >= nj || !w.is_finite() || w < 0. {
                            return Err("bad skin data".into());
                        }
                        if w > 0. {
                            row.push((id, w))
                        }
                    }
                    actor.weights.push(Weight::from(row))
                }
            }
            let ir = if pr.get("indices").is_some() {
                Some(reader(&d, b, &pr["indices"], "SCALAR")?)
            } else {
                None
            };
            let count = ir.as_ref().map_or(p.n, |x| x.n);
            if count % 3 != 0 || actor.tri.len() + count / 3 > 600000 {
                return Err("invalid triangle count".into());
            }
            for k in (0..count).step_by(3) {
                let mut t = [0; 3];
                for (c, v) in t.iter_mut().enumerate() {
                    let f = ir.as_ref().map_or(k + c, |x| x.get(k + c, 0) as usize);
                    if f >= p.n {
                        return Err("invalid vertex index".into());
                    }
                    *v = start + f;
                }
                actor.tri.push(t)
            }
            actor.parts.push(Piece {
                mesh: mi,
                primitive: pi,
                start,
                count: p.n,
                node,
            })
        }
    }
    if actor.parts.is_empty() {
        return Err("GLB has no mesh. Use an animation as the source for human_retarget.".into());
    }
    if nj > 0 {
        super::joint_map(&d)?;
        motion::skeleton(&d)?;
    }
    actor.d = d;
    actor.b = b.to_vec();
    Ok(actor)
}
impl Actor {
    pub(super) fn export(&self) -> R<Vec<u8>> {
        let (mut d, mut b) = (self.d.clone(), self.b.clone());
        if !self.weights.is_empty() && (self.painted || self.profile != "existing") {
            if self.weights.len() != self.v.len() {
                return Err("skin size differs".into());
            }
            for part in &self.parts {
                let w = &self.weights[part.start..part.start + part.count];
                let j = put(
                    &mut d,
                    &mut b,
                    "VEC4",
                    5123,
                    w.len(),
                    &w.iter()
                        .flat_map(|r| r.j)
                        .flat_map(u16::to_le_bytes)
                        .collect::<Vec<_>>(),
                );
                let a = put(
                    &mut d,
                    &mut b,
                    "VEC4",
                    5126,
                    w.len(),
                    &fbytes(w.iter().flat_map(|r| r.w)),
                );
                let att = &mut d["meshes"][part.mesh]["primitives"][part.primitive]["attributes"];
                att["JOINTS_0"] = json!(j);
                att["WEIGHTS_0"] = json!(a);
                d["nodes"][part.node]["skin"] = json!(0);
            }
        }

        // A skinned mesh is evaluated in joint space. Promote it out of identity Armature parents.
        if !self.weights.is_empty() {
            let mut promote = vec![];
            for part in &self.parts {
                for (p, nd) in arr(&d, "nodes")?.iter().enumerate() {
                    if text(nd, "name") == "Armature"
                        && nd.get("matrix").is_none()
                        && nd.get("rotation").is_none()
                        && nd.get("scale").is_none()
                        && nd.get("translation").is_none()
                        && nd["children"]
                            .as_array()
                            .is_some_and(|z| z.contains(&json!(part.node)))
                    {
                        promote.push((p, part.node));
                    }
                }
            }
            for (parent, child) in promote {
                if d["scenes"].as_array().is_some_and(|l| {
                    l.iter().any(|s| {
                        s["nodes"]
                            .as_array()
                            .is_some_and(|a| a.contains(&json!(parent)))
                    })
                }) {
                    if let Some(c) = d["nodes"][parent]["children"].as_array_mut() {
                        c.retain(|x| x != child);
                    }
                    if d["nodes"][parent]["children"]
                        .as_array()
                        .is_some_and(|c| c.is_empty())
                    {
                        if let Some(m) = d["nodes"][parent].as_object_mut() {
                            m.remove("children");
                        }
                    }
                    if let Some(sc) = d["scenes"].as_array_mut() {
                        for s in sc {
                            if let Some(a) = s["nodes"].as_array_mut() {
                                if a.contains(&json!(parent)) && !a.contains(&json!(child)) {
                                    a.push(json!(child))
                                }
                            }
                        }
                    }
                }
            }
        }
        d["buffers"][0]["byteLength"] = json!(b.len());
        if b.len() > 256 * 1024 * 1024 {
            return Err("GLB too large".into());
        }
        glb(&d, &b)
    }
}
