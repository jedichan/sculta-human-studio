use super::*;
fn mirror(name: &str) -> Option<String> {
    for (a, b) in [("_l", "_r"), ("_r", "_l"), (".L", ".R"), (".R", ".L")] {
        if let Some(p) = name.strip_suffix(a) {
            return Some(format!("{p}{b}"));
        }
    }
    if name.contains("Left") {
        Some(name.replace("Left", "Right"))
    } else if name.contains("Right") {
        Some(name.replace("Right", "Left"))
    } else {
        None
    }
}
fn brush(w: Weight, j: usize, to: f32, fallback: usize) -> Weight {
    let mut row = vec![];
    w.add(&mut row, 1.);
    row.retain(|x| x.0 != j);
    row.sort_by(|a, b| b.1.total_cmp(&a.1));
    if to > 0. {
        row.truncate(3)
    }
    if row.is_empty() {
        row.push((fallback, 1.))
    }
    let sum = row.iter().map(|e| e.1).sum::<f32>();
    for e in &mut row {
        e.1 = e.1 / sum * (1. - to)
    }
    row.push((j, to));
    Weight::from(row)
}
pub(super) fn apply(a: &mut Actor, p: &J) -> R<J> {
    if a.weights.len() != a.v.len() || a.weights.is_empty() {
        return Err("bind a character first".into());
    }
    let mode = p["mode"].as_str().unwrap_or("inspect");
    let names = a.names();
    if mode == "check" {
        let mut bad = 0;
        let mut max_err: f32 = 0.;
        for v in &a.weights {
            let err = (v.w.iter().sum::<f32>() - 1.).abs();
            max_err = max_err.max(err);
            let repeated =
                (0..4).any(|i| v.w[i] > 0. && (0..i).any(|j| v.w[j] > 0. && v.j[i] == v.j[j]));
            if repeated
                || err > 1e-5
                || v.w.iter().any(|&w| w < 0. || !w.is_finite())
                || v.j.iter().any(|&j| j as usize >= names.len())
            {
                bad += 1
            }
        }
        return Ok(json!({"invalid":bad,"max_sum_error":max_err,"vertices":a.v.len()}));
    }
    let ids = p["vertices"].as_array();
    let center = p.get("center").map(|c| vector(c, Z)).transpose()?;
    if ids.is_some() == center.is_some() {
        return Err("supply either vertices or center".into());
    }
    let mut chosen = vec![];
    if let Some(list) = ids {
        if list.is_empty() || list.len() > 350000 {
            return Err("invalid vertex list".into());
        }
        for x in list {
            let i = num(x)?;
            if i >= a.v.len() {
                return Err(format!("vertex {i} out of range"));
            }
            chosen.push((i, 1.))
        }
    }
    let radius = number(p, "radius", 0.045, 1e-6, 1e5)?;
    let strength = number(p, "strength", 1., 0., 1.)?;
    let hard = number(p, "hardness", 0.25, 0., 1.)?;
    let value = number(p, "value", 1., 0., 1.)?;
    let symmetric = p["mirror"].as_bool().unwrap_or(false);
    if symmetric && center.is_none() {
        return Err("mirror uses a sphere center".into());
    }
    let mut responses = vec![];
    for side in 0..if symmetric { 2 } else { 1 } {
        if let Some(mut c) = center {
            if side == 1 {
                c[0] = -c[0]
            }
            chosen.clear();
            for (i, &point) in a.v.iter().enumerate() {
                let r = norm(sub(point, c)) / radius;
                if r < 1. {
                    let t = ((1. - r) / (1. - hard).max(0.00001)).min(1.);
                    chosen.push((i, t * t * (3. - 2. * t)))
                }
            }
        }
        if chosen.is_empty() {
            return Err("brush did not touch any vertices".into());
        }
        let mut selected = BTreeMap::<usize, f32>::new();
        for &(i, v) in &chosen {
            selected
                .entry(a.orig[i])
                .and_modify(|t| *t = t.max(v))
                .or_insert(v);
        }
        if mode == "inspect" {
            let rows: Vec<J> = chosen
                .iter()
                .take(48)
                .map(|&(i, _)| {
                    let mut set = BTreeMap::new();
                    for k in 0..4 {
                        let w = a.weights[i];
                        if w.w[k] > 0. {
                            set.insert(&names[w.j[k] as usize], w.w[k]);
                        }
                    }
                    json!({"vertex":i,"position":a.v[i],"original":a.orig[i],"weights":set})
                })
                .collect();
            return Ok(json!({"selected":chosen.len(),"sample":rows}));
        }
        let mut links: HashMap<usize, Vec<usize>> = HashMap::new();
        if mode == "smooth" {
            for t in &a.tri {
                for &i in t {
                    let v = a.orig[i];
                    if selected.contains_key(&v) {
                        for &x in t {
                            if x != i {
                                links.entry(v).or_default().push(x)
                            }
                        }
                    }
                }
            }
        }
        let mut joint = text(p, "joint").to_string();
        if side == 1 {
            joint = mirror(&joint).unwrap_or(joint)
        }
        let j = if mode == "smooth" && joint.is_empty() {
            0
        } else {
            names
                .iter()
                .position(|n| n == &joint)
                .ok_or_else(|| format!("unknown joint {joint}"))?
        };
        let nodes = arr(&a.d["skins"][0], "joints")?;
        let fb = nodes
            .iter()
            .position(|x| {
                a.d["nodes"][x.as_u64().unwrap_or(0) as usize]["children"]
                    .as_array()
                    .is_some_and(|c| c.contains(&nodes[j]))
            })
            .unwrap_or(if j == 0 && names.len() > 1 { 1 } else { 0 });
        if fb == j && names.len() == 1 {
            return Err("cannot repaint a single-joint skin".into());
        }
        let old = a.weights.clone();
        let mut count = 0;
        for (i, &id) in a.orig.iter().enumerate() {
            let Some(f) = selected.get(&id) else { continue };
            let alpha = strength * f;
            let w = old[i];
            let prev = w.value(j);
            if mode == "smooth" {
                if let Some(list) = links.get(&id) {
                    let mut row = vec![];
                    w.add(&mut row, 1. - alpha);
                    for &other in list {
                        old[other].add(&mut row, alpha / list.len() as f32)
                    }
                    a.weights[i] = Weight::from(row);
                }
            } else {
                let new = match mode {
                    "add" => prev + value * alpha,
                    "subtract" => prev - value * alpha,
                    "set" => prev + (value - prev) * alpha,
                    "erase" => prev * (1. - alpha),
                    _ => return Err("unsupported brush mode".into()),
                };
                if (prev - new).abs() > 1e-7 {
                    a.weights[i] = brush(w, j, new.clamp(0., 1.), fb)
                }
            }
            if a.weights[i].w != w.w || a.weights[i].j != w.j {
                count += 1
            }
        }
        if count > 0 {
            a.painted = true
        }
        responses.push(json!({"joint":joint,"changed":count,"selected":chosen.len()}))
    }
    Ok(json!({"strokes":responses,"mode":mode,"normalized":true}))
}
