use super::*;
use sculta_core::Scene;
fn tool(name: &str, about: &str, properties: J, required: &[&str]) -> J {
    json!({"name":name,"description":about,"inputSchema":{"type":"object","additionalProperties":false,"properties":properties,"required":required}})
}
fn enumstr(names: &[&str]) -> J {
    json!({"type":"string","enum":names})
}
fn vec3() -> J {
    json!({"type":"array","items":{"type":"number"},"minItems":3,"maxItems":3})
}
pub fn schema() -> Vec<J> {
    let s = json!({"type":"string"});
    let b = json!({"type":"boolean"});
    let f = json!({"type":"number"});
    let i = json!({"type":"integer","minimum":0});
    let u = json!({"type":"number","minimum":0,"maximum":1});
    let mut sliders = json!({});
    for k in rig::control_keys() {
        sliders[&k] = if k == "age" {
            u.clone()
        } else if k == "height_cm" {
            json!({"type":"number","minimum":80,"maximum":260})
        } else {
            json!({"type":"number","minimum":-1,"maximum":1})
        }
    }
    sliders["targets"] = json!({"type":"object","additionalProperties":{"type":"number","minimum":-1,"maximum":1},"description":"MPFB target names returned by human targets. face/* includes expressions and visemes."});
    let brush = json!({"mode":enumstr(&["inspect","check","set","add","subtract","erase","smooth"]),"joint":s,"vertices":{"type":"array","items":i},"center":vec3(),"radius":f,"strength":u,"value":u,"hardness":u,"mirror":b});
    let mut wb = brush.clone();
    wb["strokes"] = json!({"type":"array","items":{"type":"object","properties":brush,"additionalProperties":false}});
    wb["stroke_file"] = s.clone();
    vec![
 tool("human","Native character session, separate from geometry tx. catalog/targets use query,offset,limit. open replaces character from asset ID (model, mannequin-female, etc.), uncompressed standalone path (.glb or .obj), or existing Sculta part. export to new .glb, save or reopen a recipe with .json. inspect joints, history, controls. In MCP use panel for a local URL sharing this session and close_panel to stop the view. Y up, +Z front.",json!({"action":enumstr(&["status","catalog","targets","controls","open","joints","export","save_recipe","load_recipe","undo","redo","reset","panel","close_panel"]),"path":s,"asset":s,"part":s,"query":s,"offset":i,"limit":i,"axis":enumstr(&["y","z"])}),&["action"]),
 tool("human_shape","Create or edit an MPFB human in memory. controls range -1..1, gender from feminine to masculine, age from 0 young adult to 1 older adult. height_cm overrides stature. reset starts fresh. Refit existing rig and retain painted weights. Use before adding motion.",json!({"controls":{"type":"object","properties":sliders,"additionalProperties":false},"reset":b}),&["controls"]),
 tool("human_rig","Bind the current unrigged character. Uses MPFB landmarks + weights for native topology or automatic 4-neighbor template fit for upright A/T meshes. Optional landmarks overrides global joint coordinates before binding.",json!({"profile":enumstr(&["game_engine","mixamo","mixamo_unity","default","cmu_mb","game_engine_with_breast"]),"pose":enumstr(&["auto","a","t"]),"landmarks":{"type":"object","additionalProperties":vec3()}}),&[]),
 tool("human_weights","Paint or inspect the active skin with a sphere (center, radius in model units) or zero-based vertex IDs. Modes set/add/subtract/erase/smooth. mirror pairs left and right across X=0. Four normalized influences. check validates all vertices. Batch strokes or apply a stroke_file.",wb,&[]),
 tool("human_retarget","Map a library clip ID or a raw BVH or an embedded GLB animation onto the bound character. Resample rotations, align rest axes, scale hip/root displacement. map overrides source-to-target joint names. dry_run reports coverage without committing. Export via human.",json!({"clip":s,"path":s,"animation":i,"name":s,"fps":f,"scale":f,"align_rest":b,"dry_run":b,"root_motion":enumstr(&["scaled","in_place","none"]),"map":{"type":"object","additionalProperties":{"type":"string"}}}),&[])
 ]
}
#[derive(Clone, Default)]
struct Snapshot {
    actor: Option<Arc<Actor>>,
    steps: Vec<J>,
}
#[derive(Default)]
pub struct Studio {
    pub(super) revision: u64,
    cur: Snapshot,
    past: Vec<Snapshot>,
    future: Vec<Snapshot>,
}
fn readonly(name: &str, p: &J) -> bool {
    match name {
        "human" => !matches!(text(p, "action"), "open" | "reset" | "load_recipe"),
        "human_retarget" => p["dry_run"].as_bool() == Some(true),
        "human_weights" => {
            p.get("strokes").is_none()
                && p.get("stroke_file").is_none()
                && matches!(text(p, "mode"), "inspect" | "check" | "")
        }
        _ => false,
    }
}
fn list(entries: Vec<J>, p: &J) -> R<J> {
    let get = |key: &str, default: usize| -> R<usize> {
        match p.get(key) {
            Some(x) => num(x),
            None => Ok(default),
        }
    };
    let (k, n) = (get("offset", 0)?, get("limit", 32)?.clamp(1, 200));
    let q = text(p, "query").to_lowercase();
    let matches: Vec<_> = entries
        .into_iter()
        .filter(|e| q.is_empty() || e.to_string().to_lowercase().contains(&q))
        .collect();
    Ok(
        json!({"total":matches.len(),"offset":k,"items":matches.into_iter().skip(k).take(n).collect::<Vec<_>>()}),
    )
}
fn validate(name: &str, p: &J) -> R<()> {
    static SPEC: OnceLock<Vec<J>> = OnceLock::new();
    let t = SPEC
        .get_or_init(schema)
        .iter()
        .find(|e| text(e, "name") == name)
        .ok_or("unknown human tool")?;
    let props = &t["inputSchema"]["properties"];
    for (k, v) in p.as_object().ok_or("arguments must be an object")? {
        let f = props
            .get(k)
            .ok_or_else(|| format!("unexpected {name} field {k}"))?;
        if f["enum"].as_array().is_some_and(|a| !a.contains(v)) {
            return Err(format!("invalid value for {k}"));
        }
        let ok = match text(f, "type") {
            "string" => v.is_string(),
            "integer" => v.is_u64(),
            "number" => v.is_number(),
            "boolean" => v.is_boolean(),
            "array" => v.is_array(),
            "object" => v.is_object(),
            _ => false,
        };
        if !ok {
            return Err(format!("wrong type for {k}"));
        }
    }
    for k in arr(&t["inputSchema"], "required")? {
        if p.get(k.as_str().unwrap_or("")).is_none() {
            return Err(format!("missing {k}"));
        }
    }
    Ok(())
}
fn active<'a>(s: &'a Snapshot) -> R<&'a Actor> {
    s.actor
        .as_deref()
        .ok_or_else(|| "no active character. Use human_shape or human open".into())
}
fn do_open(p: &J, roots: &[PathBuf], scene: Option<&Scene>) -> R<Actor> {
    let (id, file, part) = (text(p, "asset"), text(p, "path"), text(p, "part"));
    if [id, file, part].iter().filter(|x| !x.is_empty()).count() != 1 {
        return Err("choose one of asset, path or part".into());
    }
    if !id.is_empty() {
        if id == "mp-base" {
            return rig::shape(json!({}));
        }
        if text(lookup(assets(), id)?, "kind") != "人物" {
            return Err("a character ID is required".into());
        }
        mesh::load(item(id)?, id)
    } else if !part.is_empty() {
        let data = scene
            .ok_or("part requires an MCP geometry scene")?
            .export_part_glb_bytes(Some(part))
            .map_err(|e| e.to_string())?;
        mesh::load(&data, part)
    } else {
        let data = input(file, &["glb", "obj"], 64 * 1024 * 1024, roots)?;
        if file.to_ascii_lowercase().ends_with(".obj") {
            mesh::obj(&data, file, text(p, "axis"))
        } else {
            mesh::load(&data, file)
        }
    }
}
fn batch_paint(a: &mut Actor, p: &J, roots: &[PathBuf]) -> R<J> {
    let from_file;
    let strokes = if let Some(f) = p["stroke_file"].as_str() {
        from_file = serde_json::from_slice::<J>(&input(f, &["json"], 8 * 1024 * 1024, roots)?)
            .map_err(|e| e.to_string())?;
        Some(from_file.get("strokes").unwrap_or(&from_file))
    } else {
        p.get("strokes")
    };
    if let Some(j) = strokes {
        let s = j.as_array().ok_or("expected strokes array")?;
        if s.is_empty() || s.len() > 4096 || s.len() * a.v.len() > 160000000 {
            return Err("split brush batch into smaller arrays".into());
        }
        let mut count = 0;
        for x in s {
            validate("human_weights", x)?;
            if matches!(text(x, "mode"), "inspect" | "check" | "")
                || x.get("strokes").is_some()
                || x.get("stroke_file").is_some()
            {
                return Err("batch must contain only brush strokes".into());
            }
            let report = paint::apply(a, x)?;
            count += report["strokes"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|m| m["changed"].as_u64().unwrap_or(0))
                .sum::<u64>();
        }
        Ok(json!({"strokes":s.len(),"vertex_updates":count,"normalized":true}))
    } else {
        paint::apply(a, p)
    }
}
fn edit(s: &mut Snapshot, name: &str, p: &J, roots: &[PathBuf], scene: Option<&Scene>) -> R<J> {
    validate(name, p)?;
    let mut reset = false;
    let res = match name {
        "human" if text(p, "action") == "open" => {
            let a = do_open(p, roots, scene)?;
            let r = a.desc();
            s.actor = Some(Arc::new(a));
            reset = true;
            r
        }
        "human_shape" => {
            let prior = if p["reset"].as_bool() == Some(true) {
                None
            } else {
                s.actor.as_deref()
            };
            if prior.is_some_and(|a| a.full.is_empty() || !a.clips.is_empty()) {
                return Err("editing requires an MPFB shape before retargeting. Use reset:true to start a new one.".into());
            }
            let mut controls = prior.map_or_else(|| json!({}), |a| a.controls.clone());
            for (k, v) in p["controls"].as_object().ok_or("controls required")? {
                if k == "targets" && controls[k].is_object() {
                    for (key, val) in v.as_object().ok_or("targets must be an object")? {
                        controls[k][key] = val.clone()
                    }
                } else {
                    controls[k] = v.clone()
                }
            }
            let mut a = rig::shape(controls)?;
            reset = prior.is_none();
            if let Some(old) = prior.filter(|x| !x.profile.is_empty()) {
                let spec = s
                    .steps
                    .iter()
                    .rev()
                    .find(|x| x["tool"] == "human_rig")
                    .map(|x| x["args"].clone())
                    .unwrap_or_else(|| json!({"profile":old.profile}));
                rig::bind(&mut a, &spec)?;
                if old.painted {
                    a.weights = old.weights.clone();
                    a.painted = true;
                }
            }
            let r = a.desc();
            s.actor = Some(Arc::new(a));
            r
        }
        "human_rig" | "human_weights" | "human_retarget" => {
            let a = Arc::make_mut(s.actor.as_mut().ok_or("open or create a human first")?);
            match name {
                "human_rig" => rig::bind(a, p)?,
                "human_weights" => batch_paint(a, p, roots)?,
                _ => motion::retarget(a, p, roots)?,
            }
        }
        _ => {
            return Err(
                "recipes only support open, shape, rig, brush and retarget operations".into(),
            )
        }
    };
    if reset {
        s.steps.clear()
    }
    if !readonly(name, p) {
        s.steps.push(json!({"tool":name,"args":p}))
    }
    Ok(res)
}
impl Studio {
    fn commit(&mut self, new: Snapshot) {
        self.revision += 1;
        self.past.push(std::mem::replace(&mut self.cur, new));
        self.future.clear();
        while self.past.len() > 12
            || self.past.len() > 1
                && self
                    .past
                    .iter()
                    .filter_map(|x| x.actor.as_ref())
                    .map(|x| x.b.len() + x.v.len() * 48 + x.tri.len() * 24)
                    .sum::<usize>()
                    > 256 * 1024 * 1024
        {
            self.past.remove(0);
        }
    }
    pub fn call(&mut self, name: &str, p: &J, roots: &[PathBuf], scene: Option<&Scene>) -> R<J> {
        validate(name, p)?;
        if name == "human" {
            let path = text(p, "path");
            match text(p,"action"){
    "catalog"=>return list(assets().iter().map(|e|json!({"id":e["id"],"type":e["kind"],"name":e["name"],"zh":e["zh"],"license":e["license"],"group":e["group"]})).collect(),p),
    "targets"=>return list(meta()["targets"].as_object().expect("targets").keys().map(|k|json!(k)).collect(),p),
    "controls"=>return Ok(json!({"controls":rig::control_keys(),"age":"0 young adult to 1 old","gender":"-1 female to 1 male","height_cm":"80..260 overrides height","other":"-1..1","targets":meta()["targets"].as_object().map_or(0,|x|x.len()),"profiles":meta()["rigs"].as_object().expect("rigs").keys().collect::<Vec<_>>()})),
    "status"=>return Ok(json!({"revision":self.revision,"character":self.cur.actor.as_ref().map(|x|x.desc()),"undo":self.past.len(),"redo":self.future.len(),"operations":self.cur.steps.len()})),
    "joints"=>{let a=active(&self.cur)?;let s=motion::skeleton(&a.d)?;
     if a.weights.is_empty(){return Err("no rig".into())}
     return list(arr(&a.d["skins"][0],"joints")?.iter().enumerate().map(|(k,n)|{let i=n.as_u64().unwrap_or(0)as usize;json!({"joint":a.d["nodes"][i]["name"],"slot":k,"node":i,"position":s.world[i]})}).collect(),p)}
    "undo"|"redo"=>{
     if text(p,"action")=="undo"{let s=self.past.pop().ok_or("nothing to undo")?;self.future.push(std::mem::replace(&mut self.cur,s))}
     else{let s=self.future.pop().ok_or("nothing to redo")?;self.past.push(std::mem::replace(&mut self.cur,s))}
     self.revision+=1;
     return Ok(json!({"character":self.cur.actor.as_ref().map(|a|a.desc()),"undo":self.past.len(),"redo":self.future.len()}))
    }
    "reset"=>{self.commit(Snapshot::default());return Ok(json!({"reset":true}))}
    "export"|"save_recipe"=>{
     let a=active(&self.cur)?;let ext=if p["action"]=="export"{"glb"}else{"json"};verify_path(path,&[ext],roots)?;
     if ext=="json" && !self.cur.steps.first().is_some_and(|x| x["tool"]=="human_shape" || x["tool"]=="human" && x["args"]["action"]=="open"){
       return Err("browser uploads have no replayable source path. Export as GLB instead.".into())
     }
     let bytes=if ext=="glb"{a.export()?}else{serde_json::to_vec_pretty(&self.cur.steps).map_err(|e|e.to_string())?};
     save(path,ext,&bytes)?;return Ok(json!({"file":path,"bytes":bytes.len(),"joints":a.names().len(),"new_clips":a.clips.len()}))
    }
    "load_recipe"=>{
     let ops:Vec<J>=serde_json::from_slice(&input(path,&["json"],8*1024*1024,roots)?).map_err(|e|e.to_string())?;
     if ops.is_empty()||ops.len()>512{return Err("recipe length must be 1..512".into())}
     let mut st=Snapshot::default();for x in &ops{edit(&mut st,text(x,"tool"),&x["args"],roots,scene)?;}
     let r=active(&st)?.desc();self.commit(st);return Ok(r)
    }
    "panel"|"close_panel"=>return Err("use human panel on the command line".into()),
    "open"=>{},_=>return Err("unknown human action".into())
   }
        }
        let mut state = self.cur.clone();
        let result = edit(&mut state, name, p, roots, scene)?;
        if !readonly(name, p) {
            self.commit(state)
        }
        Ok(result)
    }
}
pub fn cli(args: &[String]) -> R<String> {
    use std::io::Read;
    let mut studio = Studio::default();
    if args.len() != 1 {
        return Err("human run <steps.json|->".into());
    }
    let mut b = vec![];
    if args[0] == "-" {
        std::io::stdin()
            .take(8 * 1024 * 1024)
            .read_to_end(&mut b)
            .map_err(|e| e.to_string())?;
    } else {
        b = input(&args[0], &["json"], 8 * 1024 * 1024, &[])?
    }
    let ops: Vec<J> = serde_json::from_slice(b.strip_prefix(&[239, 187, 191]).unwrap_or(&b))
        .map_err(|e| e.to_string())?;
    let mut resp = vec![];
    for (i, x) in ops.iter().enumerate() {
        resp.push(
            studio
                .call(text(x, "tool"), &x["args"], &[], None)
                .map_err(|e| format!("step {}: {e}", i + 1))?,
        )
    }
    serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
}
impl Studio {
    pub(super) fn download(&self) -> R<Vec<u8>> {
        active(&self.cur)?.export()
    }
    pub(super) fn upload(&mut self, key: &str, b: &[u8]) -> R<J> {
        let a = if key == "import.obj" {
            mesh::obj(b, "uploaded OBJ", "y")?
        } else {
            mesh::load(b, "uploaded GLB")?
        };
        let desc = a.desc();
        self.commit(Snapshot {
            actor: Some(Arc::new(a)),
            steps: vec![],
        });
        Ok(desc)
    }
}
