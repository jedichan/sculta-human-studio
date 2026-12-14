// Local Sculta 0.4.7 extension, 2026-12-15. GPL-3.0-or-later.
// The data stays in the original vertex order. PolyMesh is only used for read-only geometry checks.
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs::OpenOptions,
    io::Write,
    path::Path,
};

#[path = "studio.rs"]
pub mod studio;
static ASSETS: &[u8] = include_bytes!("../generated/human.bin");
const INDEX: &str = include_str!("../catalog.json");
const USAGE: &str = "Sculta · 人物资源库  /  Human library
  sculta human panel --open            本机工作台 / Open the local workbench
  sculta human run FILE.json            步骤文件 / Run steps, or - for stdin
  sculta human list [关键词]             查找资源 / Search assets
  sculta human info ID                  来源、许可和参数 / Metadata and license
  sculta human mesh ID                  网格统计 / Mesh statistics
  sculta human joints ID                骨骼名称 / List joints
  sculta human save ID FILE             提取资源 / Extract an asset
  sculta human pack FILE.glb ID [ID...] 打包同骨架动作 / Pack clips for the 66-joint model
  sculta human check                    检查数据 / Validate assets

  sculta human list 移动
  sculta human info walk
  sculta human joints rig-default
  sculta human mesh mp-base
  sculta human save mannequin-female female.glb
  sculta human pack motion.glb walk jog
  跨骨架请用 human_retarget。Use human_retarget for different rigs.";

fn index() -> Result<Vec<Value>, String> {
    serde_json::from_str(INDEX).map_err(|e| e.to_string())
}
fn text<'a>(e: &'a Value, key: &str) -> &'a str {
    e[key].as_str().unwrap_or("")
}
fn num(v: &Value) -> Result<usize, String> {
    v.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| "Expected unsigned index".to_owned())
}
fn arr<'a>(e: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    e[key]
        .as_array()
        .ok_or_else(|| format!("Missing array {key}"))
}
fn lookup<'a>(idx: &'a [Value], id: &str) -> Result<&'a Value, String> {
    idx.iter()
        .find(|e| text(e, "id").eq_ignore_ascii_case(id))
        .ok_or_else(|| format!("未知编号 {id}，请使用 human list 查询"))
}
fn bytes(e: &Value) -> Result<&'static [u8], String> {
    let pos = num(&e["offset"])?;
    ASSETS
        .get(pos..pos.saturating_add(num(&e["bytes"])?))
        .ok_or_else(|| "Invalid asset range".into())
}
fn u32at(b: &[u8], i: usize) -> Result<usize, String> {
    let a: [u8; 4] = b
        .get(i..i + 4)
        .and_then(|s| s.try_into().ok())
        .ok_or("Bad GLB field")?;
    Ok(u32::from_le_bytes(a) as usize)
}
fn parse(b: &[u8]) -> Result<(Value, &[u8]), String> {
    if b.get(0..4) != Some(b"glTF")
        || u32at(b, 4)? != 2
        || u32at(b, 8)? != b.len()
        || b.get(16..20) != Some(b"JSON")
    {
        return Err("Invalid GLB header".into());
    }
    let e = 20 + u32at(b, 12)?;
    let j: Value =
        serde_json::from_slice(b.get(20..e).ok_or("Truncated JSON")?).map_err(|e| e.to_string())?;
    if b.get(e + 4..e + 8) != Some(b"BIN\0") || e + 8 + u32at(b, e)? != b.len() {
        return Err("Invalid BIN chunk".into());
    }
    let bin = b
        .get(e + 8..)
        .and_then(|s| s.get(..num(&j["buffers"][0]["byteLength"]).ok()?))
        .ok_or("Invalid buffer size")?;
    if arr(&j, "buffers")?.len() != 1 || j.get("extensionsRequired").is_some() {
        return Err("Only standalone uncompressed GLBs accepted".into());
    }
    for v in arr(&j, "bufferViews")? {
        if num(&v["buffer"])? != 0
            || v["byteOffset"].as_u64().unwrap_or(0) as usize + num(&v["byteLength"])? > bin.len()
        {
            return Err("Invalid buffer view".into());
        }
    }
    Ok((j, bin))
}
fn joint_map(j: &Value) -> Result<BTreeMap<String, usize>, String> {
    let mut out = BTreeMap::new();
    for v in arr(&j["skins"][0], "joints")? {
        let i = num(v)?;
        let name = text(&j["nodes"][i], "name");
        if name.is_empty() || out.insert(name.into(), i).is_some() {
            return Err("Missing/duplicate joint name".into());
        }
    }
    Ok(out)
}
fn mesh(e: &Value) -> Result<Value, String> {
    if text(e, "kind") != "人物" {
        return Err("请指定含网格的角色，例如 model 或 mp-base".into());
    }
    let data = bytes(e)?;
    let g = if text(e, "file").ends_with(".obj") {
        sculta_core::import::read_obj_bytes(data)?
    } else {
        sculta_core::import::read_glb_bytes(data)?
    };
    Ok(
        json!({"id":e["id"],"static_import":true,"vertices":g.verts.len(),"faces":g.faces.len(),"materials":g.materials.len(),"source_joints":e["bones"]}),
    )
}
fn append(j: &mut Value, k: &str, v: Value) -> Result<(), String> {
    j[k].as_array_mut()
        .ok_or_else(|| format!("Not an array: {k}"))?
        .push(v);
    Ok(())
}
fn align(b: &mut Vec<u8>, v: u8) {
    while b.len() % 4 != 0 {
        b.push(v)
    }
}
fn glb(j: &Value, bin: &[u8]) -> Result<Vec<u8>, String> {
    let mut json = serde_json::to_vec(j).map_err(|e| e.to_string())?;
    align(&mut json, 32);
    let mut body = bin.to_vec();
    align(&mut body, 0);
    let total = u32::try_from(28 + json.len() + body.len()).map_err(|_| "GLB too large")?;
    let mut b = Vec::with_capacity(total as usize);
    b.extend_from_slice(b"glTF\x02\0\0\0");
    b.extend_from_slice(&total.to_le_bytes());
    for (tag, chunk) in [(b"JSON", &json), (b"BIN\0", &body)] {
        b.extend_from_slice(&(chunk.len() as u32).to_le_bytes());
        b.extend_from_slice(tag);
        b.extend_from_slice(chunk);
    }
    Ok(b)
}
// Preserve all original mesh, skin and inverse bind data. Map only tracks from the matching M2M rig.
fn pack(idx: &[Value], ids: &[String]) -> Result<Vec<u8>, String> {
    let (mut doc, base) = parse(bytes(lookup(idx, "model")?)?)?;
    let joints = joint_map(&doc)?;
    let mut data = base.to_vec();
    doc["animations"] = json!([]);
    let mut used = HashSet::new();
    for id in ids {
        let e = lookup(idx, id)?;
        if text(e, "kind") != "动作" || !used.insert(text(e, "id")) {
            return Err(format!("无效或重复的动作编号 {id}"));
        }
        let (d, b) = parse(bytes(e)?)?;
        let src = joint_map(&d)?;
        if src.keys().ne(joints.keys()) {
            return Err(format!("{id}: 骨骼名称不匹配"));
        }
        let mut anim = d["animations"][0].clone();
        for chan in anim["channels"].as_array_mut().ok_or("Missing channels")? {
            let k = num(&chan["target"]["node"])?;
            let target = text(&d["nodes"][k], "name");
            chan["target"]["node"] = json!(joints.get(target).ok_or("Invalid target")?);
        }
        let mut access = HashMap::<usize, usize>::new();
        let mut views = HashMap::<usize, usize>::new();
        for sampler in anim["samplers"].as_array_mut().ok_or("Missing samplers")? {
            for key in ["input", "output"] {
                let a = num(&sampler[key])?;
                let new = if let Some(&n) = access.get(&a) {
                    n
                } else {
                    let mut ac = d["accessors"][a].clone();
                    let vi = num(&ac["bufferView"])?;
                    let view = if let Some(&n) = views.get(&vi) {
                        n
                    } else {
                        let mut v = d["bufferViews"][vi].clone();
                        let off = v["byteOffset"].as_u64().unwrap_or(0) as usize;
                        let end = off + num(&v["byteLength"])?;
                        align(&mut data, 0);
                        v["byteOffset"] = json!(data.len());
                        data.extend_from_slice(b.get(off..end).ok_or("Invalid source byte range")?);
                        let n = arr(&doc, "bufferViews")?.len();
                        append(&mut doc, "bufferViews", v)?;
                        views.insert(vi, n);
                        n
                    };
                    ac["bufferView"] = json!(view);
                    let n = arr(&doc, "accessors")?.len();
                    append(&mut doc, "accessors", ac)?;
                    access.insert(a, n);
                    n
                };
                sampler[key] = json!(new);
            }
        }
        append(&mut doc, "animations", anim)?;
    }
    doc["buffers"][0]["byteLength"] = json!(data.len());
    doc["asset"]["generator"] = json!("Sculta 0.4.7 local Human extension + Mesh2Motion");
    glb(&doc, &data)
}
fn save(path: &str, ext: &str, content: &[u8]) -> Result<String, String> {
    if !Path::new(path)
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case(ext))
    {
        return Err(format!("文件扩展名应为 .{ext}"));
    }
    let mut f = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|e| format!("{path}: {e}"))?;
    f.write_all(content)
        .and_then(|()| f.sync_all())
        .map_err(|e| e.to_string())?;
    Ok(format!("{path}  ·  {} bytes", content.len()))
}
fn check(idx: &[Value]) -> Result<String, String> {
    let mut count = BTreeMap::new();
    let mut ids = HashSet::new();
    let mut off = 0;
    let mut tracks = 0;
    let mut meshes = 0;
    let base = joint_map(&parse(bytes(lookup(idx, "model")?)?)?.0)?;
    for e in idx {
        let id = text(e, "id");
        let kind = text(e, "kind");
        let f = text(e, "file");
        let b = bytes(e)?;
        let zero_pose =
            matches!(id, "visemes01-sil_00" | "visemes02-viseme_sil") && num(&e["size"])? == 0;
        if !ids.insert(id.to_lowercase())
            || (b.is_empty() && !zero_pose)
            || num(&e["offset"])? != off
        {
            return Err(format!("Bad entry {id}"));
        }
        off += b.len();
        *count.entry(kind).or_insert(0) += 1;
        if kind == "人物" {
            mesh(e).map_err(|s| format!("{id}: {s}"))?;
            meshes += 1;
        }
        if f.ends_with(".glb") {
            let (j, _) = parse(b)?;
            let joints = joint_map(&j)?;
            if joints.len() != num(&e["bones"])? {
                return Err(format!("{id}: joint count differs"));
            }
            if kind == "动作" {
                let clip = &j["animations"][0];
                let samplers = arr(clip, "samplers")?;
                if base.keys().ne(joints.keys()) {
                    return Err(format!("{id}: rig mismatch"));
                }
                for c in arr(clip, "channels")? {
                    let t = num(&c["target"]["node"])?;
                    let s = samplers.get(num(&c["sampler"])?).ok_or("Missing sampler")?;
                    if !base.contains_key(text(&j["nodes"][t], "name"))
                        || num(&j["accessors"][num(&s["input"])?]["count"])?
                            != num(&j["accessors"][num(&s["output"])?]["count"])?
                    {
                        return Err(format!("Damaged track {id}"));
                    }
                    tracks += 1;
                }
            }
        } else if f.ends_with(".json") {
            let _: Value = serde_json::from_slice(b).map_err(|e| e.to_string())?;
        } else if f.ends_with(".bvh") && !b.windows(6).any(|w| w == b"MOTION") {
            return Err(format!("Invalid BVH {id}"));
        }
    }
    if off != ASSETS.len() {
        return Err("Data size mismatch".into());
    }
    Ok(json!({"entries":idx.len(),"counts":count,"bytes":off,"meshes_read":meshes,"tracks":tracks,"status":"ok"}).to_string())
}
pub fn run(a: &[String]) -> Result<String, String> {
    if a.is_empty() || matches!(a[0].as_str(), "help" | "-h" | "--help") {
        return Ok(USAGE.into());
    }
    if a[0] == "panel" {
        return studio::web::launch(a.get(1).is_some_and(|x| x == "--open"));
    }
    if a[0] == "run" {
        return studio::cli(&a[1..]);
    }
    let idx = index()?;
    match (a[0].as_str(), a.len()) {
        ("list", _) => {
            let s = a[1..].join(" ").to_lowercase();
            let mut lines = Vec::new();
            for e in &idx {
                let l = format!(
                    "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    text(e, "id"),
                    text(e, "kind"),
                    text(e, "group"),
                    text(e, "name"),
                    text(e, "project"),
                    text(e, "license"),
                    text(e, "zh")
                );
                if l.to_lowercase().contains(&s) {
                    lines.push(l)
                }
            }
            if lines.is_empty() {
                return Err(format!("无匹配项 {s}"));
            }
            Ok(lines.join("\n"))
        }
        ("info", 2) => {
            let mut e = lookup(&idx, &a[1])?.clone();
            e["sha256_original"] = e["sha256"].take();
            if let Some(map) = e.as_object_mut() {
                map.remove("offset");
                map.remove("sha256");
            }
            serde_json::to_string_pretty(&e).map_err(|e| e.to_string())
        }
        ("mesh", 2) => Ok(mesh(lookup(&idx, &a[1])?)?.to_string()),
        ("joints", 2) => {
            let e = lookup(&idx, &a[1])?;
            let b = bytes(e)?;
            if text(e, "file").ends_with(".glb") {
                let (d, _) = parse(b)?;
                let mut names = joint_map(&d)?
                    .into_iter()
                    .map(|(k, v)| (v, k))
                    .collect::<Vec<_>>();
                names.sort_by_key(|x| x.0);
                Ok(names
                    .into_iter()
                    .map(|(v, k)| format!("{v}\t{k}"))
                    .collect::<Vec<_>>()
                    .join("\n"))
            } else if text(e, "kind") == "骨骼" {
                let d: Value = serde_json::from_slice(b).map_err(|e| e.to_string())?;
                Ok(d.get("bones")
                    .unwrap_or(&d)
                    .as_object()
                    .ok_or("Missing bone map")?
                    .keys()
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("\n"))
            } else {
                Err("需要有骨架的 GLB 或骨骼定义".into())
            }
        }
        ("save", 3) => {
            let e = lookup(&idx, &a[1])?;
            save(
                &a[2],
                text(e, "file").rsplit('.').next().ok_or("No extension")?,
                bytes(e)?,
            )
        }
        ("pack", 3..) => save(&a[1], "glb", &pack(&idx, &a[2..])?),
        ("check", 1) => check(&idx),
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn library_offsets_licenses_geometry_and_tracks() -> Result<(), String> {
        let idx = index()?;
        assert_eq!(idx.len(), 522);
        assert_eq!(
            idx.iter().filter(|e| text(e, "license") != "CC0").count(),
            0
        );
        let status = check(&idx)?;
        let report: Value = serde_json::from_str(&status).map_err(|e| e.to_string())?;
        assert_eq!(report["tracks"], 49500);
        assert_eq!(report["meshes_read"], 27);
        Ok(())
    }
    #[test]
    fn validate_link_table_in_memory() -> Result<(), String> {
        let idx = index()?;
        let names = idx
            .iter()
            .filter(|e| text(e, "kind") == "动作")
            .map(|e| text(e, "id").to_owned())
            .collect::<Vec<_>>();
        assert_eq!(names.len(), 250);
        let linked = pack(&idx, &names)?;
        let (d, bin) = parse(&linked)?;
        let (base, original) = parse(bytes(lookup(&idx, "model")?)?)?;
        assert!(bin.starts_with(original));
        for key in [
            "nodes",
            "meshes",
            "skins",
            "images",
            "materials",
            "textures",
        ] {
            assert_eq!(d[key], base[key]);
        }
        assert_eq!(arr(&d, "animations")?.len(), names.len());
        for (name, clip) in names.iter().zip(arr(&d, "animations")?) {
            let (src, b) = parse(bytes(lookup(&idx, name)?)?)?;
            let a = &src["animations"][0];
            assert_eq!(clip["name"], a["name"]);
            for (ch, prev) in arr(clip, "channels")?.iter().zip(arr(a, "channels")?) {
                assert_eq!(
                    d["nodes"][num(&ch["target"]["node"])?]["name"],
                    src["nodes"][num(&prev["target"]["node"])?]["name"]
                );
                assert_eq!(ch["target"]["path"], prev["target"]["path"]);
                let si = num(&ch["sampler"])?;
                for key in ["input", "output"] {
                    let left = &d["accessors"][num(&clip["samplers"][si][key])?];
                    let right = &src["accessors"][num(&a["samplers"][si][key])?];
                    for k in ["count", "byteOffset", "componentType", "type", "normalized"] {
                        assert_eq!(left[k], right[k]);
                    }
                    let v = &d["bufferViews"][num(&left["bufferView"])?];
                    let src_v = &src["bufferViews"][num(&right["bufferView"])?];
                    let x = num(&v["byteOffset"])?;
                    let y = num(&src_v["byteOffset"])?;
                    let n = num(&v["byteLength"])?;
                    assert_eq!(n, num(&src_v["byteLength"])?);
                    assert_eq!(x % 4, 0);
                    assert_eq!(bin.get(x..x + n), b.get(y..y + n));
                }
            }
        }
        Ok(())
    }
}
