//! Local-only desktop panel. No browser file paths or script execution are accepted.
use super::*;
use std::{
    hash::{BuildHasher, Hasher},
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Mutex,
    },
    time::Duration,
};
const HTML: &[u8] = include_bytes!("index.html");
fn resource(p: &str) -> Option<&'static [u8]> {
    Some(match p {
        "app.js" => include_bytes!("app.js").as_slice(),
        "three.module.min.js" => {
            include_bytes!("../generated/three/three.module.min.js").as_slice()
        }
        "three.core.min.js" => include_bytes!("../generated/three/three.core.min.js").as_slice(),
        "OrbitControls.js" => include_bytes!("../generated/three/OrbitControls.js").as_slice(),
        "loaders/GLTFLoader.js" => include_bytes!("../generated/three/GLTFLoader.js").as_slice(),
        "utils/BufferGeometryUtils.js" => {
            include_bytes!("../generated/three/BufferGeometryUtils.js").as_slice()
        }
        _ => return None,
    })
}
struct Session {
    host: String,
    token: String,
    studio: Arc<Mutex<Studio>>,
    linked: bool,
    stop: AtomicBool,
    clients: AtomicUsize,
}
fn response(s: &mut TcpStream, status: &str, ty: &str, bytes: &[u8]) {
    let _=write!(s,"HTTP/1.1 {status}\r\nContent-Type: {ty}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' blob: data:; connect-src 'self' blob:; worker-src 'self' blob:; frame-ancestors 'none'\r\n\r\n",bytes.len());
    let _ = s.write_all(bytes);
}
fn handle(s: &mut TcpStream, sess: &Session) -> R<()> {
    let mut req = vec![];
    let mut buf = [0u8; 8192];
    let end = loop {
        let n = s.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(());
        }
        req.extend_from_slice(&buf[..n]);
        if let Some(i) = req.windows(4).position(|x| x == b"\r\n\r\n") {
            break i + 4;
        }
        if req.len() > 32768 {
            return Err("header too large".into());
        }
    };
    let head = std::str::from_utf8(&req[..end]).map_err(|_| "bad header")?;
    let mut lines = head.lines();
    let mut first = lines.next().ok_or("empty")?.split_whitespace();
    let method = first.next().ok_or("empty")?;
    let path = first.next().ok_or("empty")?.split('?').next().unwrap_or("");
    let h: HashMap<String, &str> = lines
        .filter_map(|s| s.split_once(':'))
        .map(|(k, v)| (k.to_ascii_lowercase(), v.trim()))
        .collect();
    let field = |k: &str| h.get(k).copied().unwrap_or("");
    if field("host") != sess.host
        || (!field("origin").is_empty() && field("origin") != format!("http://{}", sess.host))
    {
        return Err("local origin only".into());
    }
    let p = path
        .strip_prefix(&format!("/{}/", sess.token))
        .ok_or("invalid local session")?;
    if method == "GET" {
        match p {
            "" => response(s, "200 OK", "text/html; charset=utf-8", HTML),
            "revision" => {
                let n = sess.studio.lock().map_err(|_| "busy")?.revision;
                response(s, "200 OK", "application/json", n.to_string().as_bytes())
            }
            "model.glb" => {
                let payload = sess.studio.lock().map_err(|_| "busy")?.download()?;
                response(s, "200 OK", "model/gltf-binary", &payload)
            }
            _ => {
                if let Some(js) = resource(p) {
                    response(s, "200 OK", "text/javascript; charset=utf-8", js)
                } else {
                    return Err("not found".into());
                }
            }
        }
        return Ok(());
    }
    if method != "POST"
        || field("x-sculta") != "studio"
        || field("origin") != format!("http://{}", sess.host)
    {
        return Err("local POST only".into());
    }
    let size = field("content-length")
        .parse::<usize>()
        .map_err(|_| "length required")?;
    if size > 64 * 1024 * 1024 || (p == "rpc" && size > 4 * 1024 * 1024) {
        return Err("request too large".into());
    }
    let mut body = req[end..].to_vec();
    if body.len() > size {
        return Err("incorrect body".into());
    }
    let off = body.len();
    body.resize(size, 0);
    s.read_exact(&mut body[off..]).map_err(|e| e.to_string())?;
    let mut api = sess.studio.lock().map_err(|_| "busy")?;
    let revision_ok = || field("x-revision").parse::<u64>().ok() == Some(api.revision);
    if matches!(p, "import.obj" | "import.glb") && !revision_ok() {
        return Err("模型已更新，同步后请重新操作。".into());
    }
    let data = match p {
        "import.obj" | "import.glb" => api.upload(p, &body)?,
        "rpc" => {
            let r: J = serde_json::from_slice(&body).map_err(|e| e.to_string())?;
            let tool = text(&r, "tool");
            let args = &r["args"];
            if ["path", "part", "stroke_file"]
                .iter()
                .any(|k| args.get(k).is_some())
                || tool == "human"
                    && !matches!(
                        text(args, "action"),
                        "controls"
                            | "status"
                            | "joints"
                            | "targets"
                            | "catalog"
                            | "undo"
                            | "redo"
                            | "reset"
                            | "open"
                    )
            {
                return Err("files unavailable in panel RPC".into());
            }
            let readonly = tool == "human"
                && matches!(
                    text(args, "action"),
                    "status" | "catalog" | "controls" | "joints" | "targets"
                );
            if !readonly && !revision_ok() {
                return Err("模型已更新，同步后请重新操作。".into());
            }
            let mut result = api.call(tool, args, &[], None)?;
            if tool == "human" && text(args, "action") == "status" {
                result["linked"] = json!(sess.linked)
            }
            result
        }
        "stop" => {
            sess.stop.store(true, Ordering::Release);
            json!({"stopped":true})
        }
        _ => return Err("unknown endpoint".into()),
    };
    response(s, "200 OK", "application/json", data.to_string().as_bytes());
    Ok(())
}
fn prepare(studio: Arc<Mutex<Studio>>, linked: bool) -> R<(TcpListener, Arc<Session>, String)> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| e.to_string())?;
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let host = listener
        .local_addr()
        .map_err(|e| e.to_string())?
        .to_string();
    let key = || {
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    };
    let token = format!("{:016x}{:016x}", key(), key());
    let url = format!("http://{host}/{token}/");
    let state = Arc::new(Session {
        host,
        token,
        studio,
        linked,
        clients: AtomicUsize::new(0),
        stop: AtomicBool::new(false),
    });
    Ok((listener, state, url))
}
pub fn launch(open: bool) -> R<String> {
    let (listener, state, url) = prepare(Arc::new(Mutex::new(Studio::default())), false)?;
    println!("Sculta · 本地人物工作台\n{url}\n仅监听本机。按 Ctrl+C 退出。Local only. Press Ctrl+C to quit.");
    if open {
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("explorer.exe").arg(&url).spawn();
        }
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("/usr/bin/open")
                .arg(&url)
                .spawn();
        }
        #[cfg(target_os = "linux")]
        {
            let _ = std::process::Command::new("xdg-open").arg(&url).spawn();
        }
    }
    serve(listener, state)
}

/// Each stdio connection gets its own editor. The browser can attach to that editor
/// by explicitly requesting a panel. Nothing is launched when the MCP server starts.
#[derive(Default)]
#[allow(dead_code)]
pub struct LinkedStudio {
    studio: Arc<Mutex<Studio>>,
    panel: Option<(Arc<Session>, String)>,
}
#[allow(dead_code)]
impl LinkedStudio {
    pub fn call(
        &mut self,
        name: &str,
        p: &J,
        roots: &[PathBuf],
        scene: Option<&sculta_core::Scene>,
    ) -> R<J> {
        if name == "human" {
            match text(p, "action") {
                "panel" => {
                    if self
                        .panel
                        .as_ref()
                        .is_none_or(|(s, _)| s.stop.load(Ordering::Acquire))
                    {
                        let (listener, state, url) = prepare(self.studio.clone(), true)?;
                        let child = state.clone();
                        std::thread::Builder::new()
                            .name("sculta-human-panel".into())
                            .spawn(move || {
                                let _ = serve(listener, child.clone());
                                child.stop.store(true, Ordering::Release)
                            })
                            .map_err(|e| e.to_string())?;
                        self.panel = Some((state, url));
                    }
                    return Ok(
                        json!({"url":self.panel.as_ref().unwrap().1,"linked":true,"local_only":true}),
                    );
                }
                "close_panel" => {
                    if let Some((s, _)) = self.panel.take() {
                        s.stop.store(true, Ordering::Release)
                    }
                    return Ok(json!({"closed":true,"kept_session":true}));
                }
                _ => {}
            }
        }
        self.studio
            .lock()
            .map_err(|_| "character session lock failed")?
            .call(name, p, roots, scene)
    }
}
fn serve(listener: TcpListener, state: Arc<Session>) -> R<String> {
    while !state.stop.load(Ordering::Acquire) {
        match listener.accept() {
            Ok((mut s, _)) => {
                if state.clients.load(Ordering::Relaxed) >= 16 {
                    continue;
                }
                let sess = state.clone();
                sess.clients.fetch_add(1, Ordering::Relaxed);
                std::thread::spawn(move || {
                    let _ = s.set_nonblocking(false);
                    let _ = s.set_read_timeout(Some(Duration::from_secs(10)));
                    let _ = s.set_write_timeout(Some(Duration::from_secs(30)));
                    if let Err(e) = handle(&mut s, &sess) {
                        response(
                            &mut s,
                            "400 Bad Request",
                            "text/plain; charset=utf-8",
                            e.as_bytes(),
                        )
                    }
                    sess.clients.fetch_sub(1, Ordering::Relaxed);
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(5))
            }
            Err(e) => return Err(e.to_string()),
        }
    }
    std::thread::sleep(Duration::from_millis(100));
    Ok("本地工作台已关闭".into())
}
