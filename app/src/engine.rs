// LauncherZapretByVoron v1.5.0 — core engine layer (port of service.bat logic)
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The app itself is a GUI process without a console, so every child console
/// tool (sc, tasklist, reg, whoami, netsh, powershell...) would otherwise get
/// a freshly allocated console window that flashes on screen. This flag hides it.
pub const CREATE_NO_WINDOW: u32 = 0x08000000;

pub const APP_VERSION: &str = "1.5.0";
pub const APP_NAME: &str = "LauncherZapretByVoron";
pub const SERVICE_NAME: &str = "zapret";

// ---------------------------------------------------------------- utilities

pub fn decode_console(bytes: &[u8]) -> String {
    // Console tools on Russian Windows emit the OEM codepage (cp866): sc/netsh/
    // tasklist messages turn into mojibake under a plain UTF-8 lossy decode.
    // Try UTF-8 first, then fall back to cp866.
    let decoded = match std::str::from_utf8(bytes) {
        Ok(s) => std::borrow::Cow::Borrowed(s),
        Err(_) => match encoding_rs::Encoding::for_label(b"cp866") {
            Some(enc) => enc.decode(bytes).0,
            None => String::from_utf8_lossy(bytes),
        },
    };
    decoded.replace("\r\n", "\n").trim().to_string()
}

pub fn run(program: &str, args: &[&str]) -> (i32, String) {
    match Command::new(program).args(args).creation_flags(CREATE_NO_WINDOW).output() {
        Ok(o) => {
            let mut s = decode_console(&o.stdout);
            let err = decode_console(&o.stderr);
            if !err.is_empty() {
                if !s.is_empty() { s.push('\n'); }
                s.push_str(&err);
            }
            (o.status.code().unwrap_or(-1), s)
        }
        Err(e) => (-1, format!("spawn failed: {e}")),
    }
}

pub fn strip_quotes(s: &str) -> String {
    s.trim().trim_matches('"').to_string()
}

// Service state numbers are locale-independent: 1 STOPPED, 2 START_PENDING,
// 3 STOP_PENDING, 4 RUNNING.
pub fn service_state(name: &str) -> Option<u32> {
    let (code, out) = run("sc", &["query", name]);
    if code != 0 { return None; }
    for line in out.lines() {
        let l = line.to_lowercase();
        if l.contains("state") || l.contains("состояние") {
            if let Some(pos) = l.find(':') {
                let rest = &line[pos + 1..];
                // `STATE : 4 RUNNING` — the number is behind a space.
                let num: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
                if !num.is_empty() { return num.parse::<u32>().ok(); }
            }
        }
    }
    None
}

pub fn is_process_running(image: &str) -> bool {
    let (_, out) = run("tasklist", &["/FI", &format!("IMAGENAME eq {image}")]);
    out.to_lowercase().contains(&image.to_lowercase())
}

pub fn service_state_name(code: u32) -> &'static str {
    match code { 1 => "STOPPED", 2 => "START_PENDING", 3 => "STOP_PENDING", 4 => "RUNNING", _ => "UNKNOWN" }
}

// High mandatory level SID exists only in an elevated token (locale-independent).
pub fn is_elevated() -> bool {
    let (_, out) = run("whoami", &["/groups"]);
    out.contains("S-1-16-12288")
}

// ---------------------------------------------------------------- settings

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GameFilter {
    pub mode: String,
    pub tcp: String,
    pub udp: String,
}

impl Default for GameFilter {
    fn default() -> Self {
        GameFilter { mode: "disabled".into(), tcp: "1024-65535".into(), udp: "1024-65535".into() }
    }
}

#[derive(Serialize, Clone, Debug)]
pub struct WsMode {
    pub name: String,
    pub actions: String,
    pub extra: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Settings {
    pub game_filter: GameFilter,
    pub game_filter_file_present: bool,
    pub game_filter_valid: bool,
    pub youtube_ws_mode: String,
    pub youtube_ws_options: String,
    pub youtube_ws_profile: String,
    pub check_updates_enabled: bool,
    pub ipset_status: String,
    pub ipset_lines: usize,
    pub current_strategy: String,
    pub app_version: String,
    pub engine_version: String,
    pub elevated: bool,
    pub engine_root: String,
}

pub fn validate_port_range(s: &str) -> bool {
    let s = s.replace(' ', "");
    if s.is_empty() { return false; }
    for item in s.split(',') {
        if item.is_empty() { return false; }
        let (a, b) = match item.split_once('-') {
            Some((a, b)) => (a, b),
            None => (item, item),
        };
        if a.len() > 5 || b.len() > 5 || a.is_empty() || b.is_empty() { return false; }
        if !a.chars().all(|c| c.is_ascii_digit()) || !b.chars().all(|c| c.is_ascii_digit()) { return false; }
        let (x, y): (u32, u32) = (a.parse().unwrap_or(0), b.parse().unwrap_or(0));
        if x == 0 || y == 0 || x > 65535 || y > 65535 || x > y { return false; }
    }
    true
}

// WS mode table — same order and values as service.bat :youtube_ws_mode
pub fn ws_modes() -> Vec<WsMode> {
    vec![
        WsMode { name: "disabled".into(), actions: String::new(), extra: String::new() },
        WsMode {
            name: "ws-fake".into(),
            actions: "--lua-desync=fake:blob=gz:tcp_seq=-10000:tcp_ack=-66000:ip_id=zero:repeats=5 --lua-desync=multidisorder:pos=1,midsld:ip_id=zero".into(),
            extra: "--blob=gz:0x00000000".into(),
        },
        WsMode {
            name: "ws-disorder".into(),
            actions: "--lua-desync=multidisorder:pos=1,midsld-1:ip_id=zero".into(),
            extra: String::new(),
        },
        WsMode {
            name: "ws-disorder2".into(),
            actions: "--lua-desync=multidisorder:pos=1,sld+2,midsld+2,endhost-3:ip_id=zero".into(),
            extra: String::new(),
        },
    ]
}

// ---------------------------------------------------------------- engine

pub struct Engine {
    pub root: PathBuf,
}

impl Engine {
    pub fn new(root: PathBuf) -> Engine { Engine { root } }

    pub fn bin(&self) -> PathBuf { self.root.join("bin") }
    pub fn lists(&self) -> PathBuf { self.root.join("lists") }
    pub fn lua(&self) -> PathBuf { self.root.join("lua") }
    pub fn utils(&self) -> PathBuf { self.root.join("utils") }

    fn flag(&self, name: &str) -> PathBuf { self.utils().join(name) }
    fn list(&self, name: &str) -> PathBuf { self.lists().join(name) }

    // ---- game filter ----
    pub fn game_filter(&self) -> GameFilter {
        let mut gf = GameFilter::default();
        let path = self.flag("game_filter.enabled");
        if !path.exists() { return gf; }
        let text = read_text(&path);
        for line in text.lines() {
            let (k, v) = match line.split_once('=') { Some((k, v)) => (k.trim().to_lowercase(), v.trim().to_string()), None => continue };
            match k.as_str() {
                "mode" => gf.mode = v,
                "all" => gf.mode = "all".into(),
                "tcp" => { if v.is_empty() { gf.mode = "tcp".into() } else { gf.tcp = v } }
                "udp" => { if v.is_empty() { gf.mode = "udp".into() } else { gf.udp = v } }
                _ => {}
            }
        }
        gf
    }

    pub fn save_game_filter(&self, gf: &GameFilter) -> Result<(), String> {
        let path = self.flag("game_filter.enabled");
        let content = format!("mode={}\ntcp={}\nudp={}\n", gf.mode, gf.tcp, gf.udp);
        std::fs::write(&path, content).map_err(|e| format!("cannot write game_filter.enabled: {e}"))
    }

    // ---- youtube ws ----
    pub fn ws_requested_mode(&self) -> String {
        let path = self.flag("youtube_ws.enabled");
        if !path.exists() { return "ws-disorder".into(); }
        for line in read_text(&path).lines() {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim().eq_ignore_ascii_case("mode") { return v.trim().to_string(); }
            }
        }
        "ws-disorder".into()
    }

    pub fn ws_state(&self) -> WsMode {
        let requested = self.ws_requested_mode();
        let modes = ws_modes();
        let mut chosen = modes[0].clone();
        for m in &modes {
            if m.name.eq_ignore_ascii_case(&requested) { chosen = m.clone(); break; }
        }
        chosen
    }

    pub fn save_ws_mode(&self, mode: &str) -> Result<(), String> {
        let path = self.flag("youtube_ws.enabled");
        std::fs::write(&path, format!("mode={mode}\n")).map_err(|e| e.to_string())
    }

    pub fn ws_options(&self) -> String {
        let m = self.ws_state();
        if m.name == "disabled" { return String::new(); }
        let mut opts = "--wf-tcp-empty=1 --ipcache-hostname=1 \
            --lua-init=@\"..\\lua\\wssize-compensate.lua\" \
            --lua-init=@\"..\\lua\\wssize-retry.lua\""
            .replace("            ", "");
        if !m.extra.is_empty() { opts.push(' '); opts.push_str(&m.extra); }
        opts
    }

    pub fn ws_profile(&self) -> String {
        let m = self.ws_state();
        if m.name == "disabled" { return String::new(); }
        let actions = m.actions.clone();
        format!("--name=GooglevideoWS --filter-tcp=443 --hostlist-domains=googlevideo.com \
            --payload=all --in-range=-s1 --lua-desync=wssize_first_retry --lua-desync=wssize_compensate \
            --in-range=x --lua-desync=wssize:wsize=1:scale=1 --payload=tls_client_hello {actions} --new")
            .replace("            ", "")
    }

    // ---- check updates ----
    pub fn check_updates_enabled(&self) -> bool { self.flag("check_updates.enabled").exists() }

    pub fn set_check_updates(&self, enabled: bool) -> Result<(), String> {
        let path = self.flag("check_updates.enabled");
        if enabled { std::fs::write(&path, "ENABLED \n").map_err(|e| e.to_string()) }
        else { if path.exists() { std::fs::remove_file(&path).map_err(|e| e.to_string())?; } Ok(()) }
    }

    // ---- user lists (parity with :load_user_lists) ----
    pub fn ensure_user_lists(&self) -> Vec<String> {
        let mut created = Vec::new();
        let f1 = self.list("ipset-exclude-user.txt");
        if !f1.exists() {
            let _ = std::fs::write(&f1, "203.0.113.113/32\n");
            created.push("ipset-exclude-user.txt".into());
        }
        let f2 = self.list("list-general-user.txt");
        if !f2.exists() {
            let _ = std::fs::write(&f2, "# Never leave this file empty\ndomain.example.abc\n");
            created.push("list-general-user.txt".into());
        }
        let f3 = self.list("list-exclude-user.txt");
        if !f3.exists() {
            let _ = std::fs::write(&f3, "domain.example.abc\n");
            created.push("list-exclude-user.txt".into());
        }
        created
    }

    // ---- ipset status/switch (parity with :ipset_switch_status) ----
    pub fn ipset_status(&self) -> String {
        let path = self.list("ipset-all.txt");
        let text = read_text(&path);
        let lines = text.lines().filter(|l| !l.trim().is_empty()).count();
        if lines == 0 { return "any".into(); }
        if text.contains("203.0.113.113/32") { return "none".into(); }
        "loaded".into()
    }

    pub fn ipset_switch(&self, target: &str) -> Result<String, String> {
        let path = self.list("ipset-all.txt");
        let backup = self.list("ipset-all.txt.backup");
        match target {
            "none" => {
                if !backup.exists() {
                    std::fs::copy(&path, &backup).map_err(|e| e.to_string())?;
                }
                std::fs::write(&path, "203.0.113.113/32\n").map_err(|e| e.to_string())?;
                Ok(format!("switched to none (backup saved: {})", backup.display()))
            }
            "any" => {
                std::fs::write(&path, "").map_err(|e| e.to_string())?;
                Ok("switched to any".into())
            }
            "loaded" => {
                if !backup.exists() { return Err("no backup to restore — update the list first".into()); }
                std::fs::copy(&backup, &path).map_err(|e| e.to_string())?;
                Ok("switched to loaded".into())
            }
            _ => Err(format!("unknown ipset mode: {target}")),
        }
    }

    // ---- fakes ----
    pub fn fakes(&self) -> Vec<FakeEntry> {
        let bin = self.bin();
        let mut entries = Vec::new();
        let active_discord = sha256(&bin.join("ACTIVE_DISCORD_UDP.bin"));
        let active_game = sha256(&bin.join("ACTIVE_GAME_UDP.bin"));
        if let Ok(rd) = std::fs::read_dir(&bin) {
            for e in rd.flatten() {
                let p = e.path();
                if !p.is_file() || p.extension().map(|x| x != "bin").unwrap_or(true) { continue; }
                let stem = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                if stem.starts_with("ACTIVE_") { continue; }
                let h = sha256(&p).unwrap_or_default();
                let is_current = (Some(h.as_str())) == active_discord.as_deref();
                let is_current_game = (Some(h.as_str())) == active_game.as_deref();
                entries.push(FakeEntry {
                    name: stem,
                    path: p.to_string_lossy().to_string(),
                    hash: h,
                    current_discord: is_current,
                    current_game: is_current_game,
                });
            }
        }
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        entries
    }

    pub fn replace_active_fake(&self, kind: &str, fake_name: &str) -> Result<String, String> {
        let bin = self.bin();
        let active = match kind {
            "discord" => bin.join("ACTIVE_DISCORD_UDP.bin"),
            "game" => bin.join("ACTIVE_GAME_UDP.bin"),
            _ => return Err("unknown fake type".into()),
        };
        let source = bin.join(format!("{fake_name}.bin"));
        if !source.exists() { return Err(format!("fake file not found: {fake_name}.bin")); }
        // Non-destructive: keep a backup of the replaced active fake.
        let backups = self.root.join("backups");
        let _ = std::fs::create_dir_all(&backups);
        if active.exists() {
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
            let copy = backups.join(format!("{kind}_{stamp}.bin"));
            let _ = std::fs::copy(&active, &copy);
        }
        std::fs::copy(&source, &active).map_err(|e| e.to_string())?;
        Ok(format!("active {kind} fake replaced with {fake_name} (previous saved to backups/)"))
    }

    // ---- strategies ----
    pub fn strategies(&self) -> Vec<Strategy> {
        let mut files: Vec<PathBuf> = Vec::new();
        if let Ok(rd) = std::fs::read_dir(&self.root) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_file() && p.extension().map(|x| x == "bat").unwrap_or(false) {
                    let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                    if name.to_lowercase().starts_with("service") { continue; }
                    files.push(p);
                }
            }
        }
        files.sort_by(|a, b| numeric_key(&a) .cmp(&numeric_key(&b)));
        let gf = self.game_filter();
        let mut out = Vec::new();
        for p in files {
            let text = read_text(&p);
            let name = p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            if let Some(args) = parse_winws_args(&text) {
                let resolved = self.resolve_args(&args, &gf);
                out.push(Strategy {
                    file: p.to_string_lossy().to_string(),
                    name,
                    args: resolved.clone(),
                    profiles: profile_names(&resolved),
                    desync_count: resolved.matches("--lua-desync=").count(),
                    tcp_out: first_flag(&resolved, "--wf-tcp-out").unwrap_or_default(),
                    udp_out: first_flag(&resolved, "--wf-udp-out").unwrap_or_default(),
                });
            }
        }
        out
    }

    pub fn resolve_args(&self, raw: &str, gf: &GameFilter) -> String {
        // Parity with service.bat :game_switch_status — the inactive protocol
        // always gets port 12, not the saved range.
        let (game, tcp, udp) = match gf.mode.as_str() {
            "all" => (gf.tcp.clone(), gf.tcp.clone(), gf.udp.clone()),
            "tcp" => (gf.tcp.clone(), gf.tcp.clone(), "12".to_string()),
            "udp" => (gf.udp.clone(), "12".to_string(), gf.udp.clone()),
            _ => ("12".to_string(), "12".to_string(), "12".to_string()),
        };
        let s = raw
            .replace("%BIN%", ".\\")
            .replace("%LISTS%", "..\\lists\\")
            .replace("%LUA%", "..\\lua\\")
            .replace("%GameFilterTCP%", &tcp)
            .replace("%GameFilterUDP%", &udp)
            .replace("%GameFilter%", &game)
            .replace("%YoutubeWSOptions%", &self.ws_options())
            .replace("%YoutubeWSProfile%", &self.ws_profile());
        s.split_whitespace().collect::<Vec<_>>().join(" ")
    }

    // ---- service ----
    /// Strategy recorded for the installed service (registry). Empty when no
    /// service is installed.
    pub fn current_service_strategy(&self) -> String {
        let (code, out) = run("reg", &["query", r"HKLM\System\CurrentControlSet\Services\zapret", "/v", "zapret-discord-youtube"]);
        if code != 0 { return String::new(); }
        for line in out.lines() {
            if line.trim().starts_with("zapret-discord-youtube") {
                if let Some(pos) = line.find("REG_SZ") { return strip_quotes(&line[pos + 6..]); }
            }
        }
        String::new()
    }

    /// Strategy to display: the installed service's strategy, or — when no
    /// service exists but a standalone winws2 is running — the strategy recorded
    /// at launch. The original tool only records the service strategy, so a
    /// standalone run would otherwise show nothing.
    pub fn current_strategy(&self) -> String {
        let svc = self.current_service_strategy();
        if !svc.is_empty() { return svc; }
        if is_process_running("winws2.exe") {
            return self.read_standalone_strategy();
        }
        // No winws2 running: drop a stale marker so the UI stays truthful.
        let f = self.standalone_strategy_file();
        if f.exists() { let _ = std::fs::remove_file(&f); }
        String::new()
    }

    // ---- standalone strategy marker ----
    // A standalone winws2 (started from a .bat or the app) leaves no trace, so
    // keep a small marker file in utils/ to show which strategy is running.
    pub fn standalone_strategy_file(&self) -> PathBuf { self.utils().join("standalone_strategy.txt") }

    pub fn read_standalone_strategy(&self) -> String {
        let p = self.standalone_strategy_file();
        if !p.exists() { return String::new(); }
        read_text(&p).trim().to_string()
    }

    pub fn write_standalone_strategy(&self, name: &str) {
        let _ = std::fs::write(self.standalone_strategy_file(), name);
    }

    pub fn clear_standalone_strategy(&self) {
        let f = self.standalone_strategy_file();
        if f.exists() { let _ = std::fs::remove_file(&f); }
    }

    pub fn install_service(&self, strategy_file: &str) -> Result<String, String> {
        if !self.bin().join("winws2.exe").exists() { return Err("bin/winws2.exe not found".into()); }
        let text = read_text(Path::new(strategy_file));
        let raw = parse_winws_args(&text).ok_or("could not read winws2 command from the strategy file")?;
        let args = self.resolve_args(&raw, &self.game_filter());
        let exe = self.bin().join("winws2.exe");
        // Upstream: binPath= "\"...winws2.exe\" !ARGS!" — args already start with --chdir.
        let binpath = format!("\"{}\" {}", exe.display(), args);
        let name = Path::new(strategy_file).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();

        let (code, out) = run("sc", &["delete", SERVICE_NAME]);
        let _ = (code, out);
        let (code, out) = run("sc", &["create", SERVICE_NAME, "binPath=", &binpath, "DisplayName=", "zapret", "start=", "auto"]);
        if code != 0 { return Err(format!("sc create failed: {out}")); }
        let _ = run("sc", &["description", SERVICE_NAME, "Zapret DPI bypass software"]);
        let (_, _) = run("net", &["stop", SERVICE_NAME]);
        let (code, out) = run("sc", &["start", SERVICE_NAME]);
        run("reg", &["add", r"HKLM\System\CurrentControlSet\Services\zapret", "/v", "zapret-discord-youtube", "/t", "REG_SZ", "/d", &name, "/f"]);
        if code != 0 { return Err(format!("service created but start failed: {out}")); }
        Ok(format!("service installed with strategy '{name}' and started"))
    }

    pub fn remove_service(&self) -> String {
        let mut log = Vec::new();
        if service_state(SERVICE_NAME).is_some() {
            let (c, o) = run("net", &["stop", SERVICE_NAME]);
            log.push(format!("net stop: {o}"));
            let (c2, o2) = run("sc", &["delete", SERVICE_NAME]);
            log.push(format!("sc delete: {o2}"));
            if c != 0 && c2 != 0 { log.push("service was not installed".into()); }
        } else {
            log.push("service 'zapret' is not installed".into());
        }
        if is_process_running("winws2.exe") || is_process_running("winws.exe") {
            let (_, o) = run("taskkill", &["/IM", "winws.exe", "/IM", "winws2.exe", "/F"]);
            log.push(format!("taskkill: {o}"));
        }
        if service_state("WinDivert").is_some() {
            let (_, o) = run("net", &["stop", "WinDivert"]);
            log.push(format!("WinDivert stop: {o}"));
            let (_, o2) = run("sc", &["delete", "WinDivert"]);
            log.push(format!("WinDivert delete: {o2}"));
        }
        let (_, o) = run("sc", &["delete", "WinDivert14"]);
        log.push(format!("WinDivert14 delete: {o}"));
        self.clear_standalone_strategy();
        log.join("\n")
    }

    pub fn tcp_enable(&self) -> String {
        let (_, out) = run("netsh", &["interface", "tcp", "show", "global"]);
        let low = out.to_lowercase();
        if low.contains("timestamps") && (low.contains("enabled") || low.contains("включ")) {
            return "TCP timestamps already enabled".into();
        }
        let (code, o) = run("netsh", &["interface", "tcp", "set", "global", "timestamps=enabled"]);
        if code == 0 { "TCP timestamps enabled".into() } else { format!("failed to enable TCP timestamps: {o}") }
    }

    pub fn check_hosts(&self) -> Result<String, String> {
        let hosts = Path::new(r"C:\Windows\System32\drivers\etc\hosts");
        if !hosts.exists() {
            return Err("hosts file not found".to_string());
        }
        let text = read_text(hosts);
        let n = text.lines().count();
        let suspicious = text.lines().filter(|l| l.contains("127.0.0.1") || l.contains("0.0.0.0")).count();
        if suspicious > 0 {
            return Ok(format!("hosts file present ({} lines), {} suspicious entries", n, suspicious));
        }
        Ok(format!("hosts file present ({} lines), no suspicious entries", n))
    }

    pub fn update_ipset(&self) -> Result<String, String> {
        let body = fetch_text(IPSET_URL)?;
        let len = body.len();
        let path = self.list("ipset-all.txt");
        std::fs::write(&path, &body).map_err(|e| format!("failed to write ipset list: {}", e))?;
        Ok(format!("ipset list updated ({len} bytes)"))
    }

    // ---- settings snapshot ----
    pub fn settings(&self) -> Settings {
        let gf = self.game_filter();
        let valid = validate_port_range(&gf.tcp) && validate_port_range(&gf.udp);
        Settings {
            game_filter: gf.clone(),
            game_filter_file_present: self.flag("game_filter.enabled").exists(),
            game_filter_valid: valid,
            youtube_ws_mode: self.ws_requested_mode(),
            youtube_ws_options: self.ws_options(),
            youtube_ws_profile: self.ws_profile(),
            check_updates_enabled: self.check_updates_enabled(),
            ipset_status: self.ipset_status(),
            ipset_lines: read_text(&self.list("ipset-all.txt")).lines().filter(|l| !l.trim().is_empty()).count(),
            current_strategy: self.current_strategy(),
            app_version: APP_VERSION.to_string(),
            engine_version: engine_version(self),
            elevated: is_elevated(),
            engine_root: self.root.to_string_lossy().to_string(),
        }
    }
}

pub fn engine_version(engine: &Engine) -> String {
    let text = read_text(&engine.root.join("service.bat"));
    for line in text.lines() {
        if let Some(pos) = line.find("LOCAL_VERSION=") {
            return strip_quotes(&line[pos + 14..]);
        }
    }
    "unknown".into()
}

// ---------------------------------------------------------------- strategies

#[derive(Serialize, Clone, Debug)]
pub struct Strategy {
    pub file: String,
    pub name: String,
    pub args: String,
    pub profiles: Vec<String>,
    pub desync_count: usize,
    pub tcp_out: String,
    pub udp_out: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct FakeEntry {
    pub name: String,
    pub path: String,
    pub hash: String,
    pub current_discord: bool,
    pub current_game: bool,
}

fn numeric_key(p: &Path) -> String {
    let name = p.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut out = String::new();
    let chars: Vec<char> = name.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let mut num = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() { num.push(chars[i]); i += 1; }
            while num.len() < 8 { num.insert(0, '0'); }
            out.push_str(&num);
        } else { out.push(chars[i]); i += 1; }
    }
    out
}

// Mirrors service.bat :service_install arg capture.
pub fn parse_winws_args(text: &str) -> Option<String> {
    // Parity with service.bat :service_install. Two subtleties of the batch
    // original that are easy to miss:
    //   1. `for /f` skips EMPTY lines — they must not end the capture;
    //   2. the tail of the `start ...` line itself goes through the `^`
    //      handling, so its trailing caret is stripped too.
    let mut capture = 0;
    let mut args = String::from("--chdir");
    for line in text.lines() {
        let l = line.trim_end_matches('\r');
        let mut cur: String;
        if capture == 0 {
            let low = l.to_lowercase();
            if !low.starts_with("start ") || !low.contains("winws2.exe") { continue; }
            let pos = low.find("winws2.exe").unwrap();
            // Upstream strips everything through `winws2.exe"` — skip the
            // closing quote too, otherwise a stray `"` leaks into the args.
            let mut rest = &l[pos + 10..];
            if rest.starts_with('"') { rest = &rest[1..]; }
            cur = rest.trim().to_string();
            capture = 1;
        } else {
            cur = l.trim().to_string();
        }
        if cur.is_empty() { continue; }
        if cur.ends_with('^') {
            cur.pop();
        } else {
            capture = 2;
        }
        let cur = cur.trim();
        if !cur.is_empty() {
            args.push(' ');
            args.push_str(cur);
        }
        if capture == 2 { break; }
    }
    if capture != 2 { return None; }
    Some(args)
}

/// Split a shell-style argument string the way cmd.exe would: whitespace
/// separates tokens, but quoted sections are kept intact and the quote
/// characters themselves are dropped. This yields the plain, unquoted tokens
/// winws2 expects. The original .bat launchers use quotes only for grouping
/// (paths have no spaces; `--name="Domain Quic"` does), and the C runtime
/// strips them before winws2 reads the value. Passing the quotes through
/// Rust's `Command::args` instead would escape them to `\"`, which winws2's
/// parser misreads — it then swallows the rest of the command line as one
/// bogus file name ("bad file '...'").
pub fn split_shell_args(s: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut started = false;
    for ch in s.chars() {
        if ch == '"' {
            in_quotes = !in_quotes;
            started = true;
        } else if ch.is_whitespace() && !in_quotes {
            if started {
                tokens.push(std::mem::take(&mut cur));
                started = false;
            }
        } else {
            cur.push(ch);
            started = true;
        }
    }
    if started {
        tokens.push(cur);
    }
    tokens
}

fn profile_names(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    for chunk in args.split("--new") {
        if let Some(pos) = chunk.find("--name=") {
            let rest = &chunk[pos + 7..];
            let name: String = rest.chars().take_while(|c| *c != ' ').collect();
            let name = name.trim_matches('"').trim();
            if !name.is_empty() { out.push(name.to_string()); }
        }
    }
    out
}

fn first_flag(args: &str, flag: &str) -> Option<String> {
    for tok in args.split_whitespace() {
        if tok.starts_with(flag) { return Some(tok[flag.len()..].to_string()); }
    }
    None
}

pub fn read_text(path: &Path) -> String {
    match std::fs::read(path) {
        Ok(b) => {
            let s = String::from_utf8_lossy(&b).to_string();
            s.trim_start_matches('\u{feff}').to_string()
        }
        Err(_) => String::new(),
    }
}

// ---------------------------------------------------------------- updates

pub const VERSION_URL: &str = "https://raw.githubusercontent.com/Flowseal/zapret-discord-youtube/main/.service/version.txt";
pub const RELEASE_URL: &str = "https://github.com/Flowseal/zapret-discord-youtube/releases/tag/";
pub const DOWNLOAD_URL: &str = "https://github.com/Flowseal/zapret-discord-youtube/releases/latest";
pub const IPSET_URL: &str = "https://raw.githubusercontent.com/Flowseal/zapret-discord-youtube/refs/heads/main/.service/ipset-service.txt";
pub const HOSTS_URL: &str = "https://raw.githubusercontent.com/Flowseal/zapret-discord-youtube/refs/heads/main/.service/hosts";

pub fn fetch_text(url: &str) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new().timeout_read(std::time::Duration::from_secs(10)).build();
    let resp = agent.get(url).set("Cache-Control", "no-cache").call().map_err(|e| e.to_string())?;
    Ok(resp.into_string().map_err(|e| e.to_string())?)
}

pub fn sha256(path: &Path) -> Option<String> {
    let data = std::fs::read(path).ok()?;
    let mut h = Sha256::new();
    h.update(&data);
    Some(hex(&h.finalize()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn compare_versions(local: &str, remote: &str) -> bool {
    let pl: Vec<u32> = local.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    let pr: Vec<u32> = remote.split('.').map(|x| x.parse().unwrap_or(0)).collect();
    for i in 0..pl.len().max(pr.len()) {
        let a = pl.get(i).copied().unwrap_or(0);
        let b = pr.get(i).copied().unwrap_or(0);
        if b > a { return true; }
        if a > b { return false; }
    }
    false
}

// ---------------------------------------------------------------- diagnostics

#[derive(Serialize, Clone, Debug)]
pub struct Check {
    pub name: String,
    pub status: String, // ok | warn | fail
    pub message: String,
}

pub fn diagnostics(engine: &Engine) -> Vec<Check> {
    let mut checks: Vec<Check> = Vec::new();
    let push = |name: &str, status: &str, message: String, checks: &mut Vec<Check>| {
        checks.push(Check { name: name.to_string(), status: status.to_string(), message });
    };

    push("Path", "ok", format!("engine root: {}", engine.root.display()), &mut checks);

    // Base Filtering Engine
    match service_state("BFE") {
        Some(4) => push("Base Filtering Engine", "ok", "BFE is running".into(), &mut checks),
        _ => push("Base Filtering Engine", "fail", "BFE is not running — required for zapret".into(), &mut checks),
    }

    // Proxy
    let (_, out) = run("reg", &["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyEnable"]);
    let proxy_on = out.contains("0x1");
    if proxy_on {
        let (_, p) = run("reg", &["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings", "/v", "ProxyServer"]);
        let server = p.split_whitespace().last().unwrap_or("").to_string();
        push("Proxy", "warn", format!("system proxy enabled: {server} — make sure it is valid"), &mut checks);
    } else {
        push("Proxy", "ok", "no system proxy".into(), &mut checks);
    }

    let msg = engine.tcp_enable();
    let status = if msg.contains("failed") { "fail" } else { "ok" };
    push("TCP timestamps", status, msg, &mut checks);

    if is_process_running("AdguardSvc.exe") {
        push("Adguard", "fail", "Adguard process found — may break Discord (issue #417)".into(), &mut checks);
    } else {
        push("Adguard", "ok", "no Adguard process".into(), &mut checks);
    }

    let (_, all) = run("sc", &["query"]);
    let low = all.to_lowercase();
    for (label, needle, hint) in [
        ("Killer", "killer", "Killer services conflict with zapret (issue #2512)"),
        ("Intel Connectivity", "intel connectivity", "Intel Connectivity Network Service conflicts with zapret"),
        ("Check Point", "tracsrvwrapper", "Check Point conflicts with zapret"),
        ("VPN", "vpn", "VPN services found — some VPNs conflict with zapret"),
    ] {
        if low.contains(needle) {
            push(label, "fail", hint.to_string(), &mut checks);
        } else {
            push(label, "ok", format!("{label} check passed"), &mut checks);
        }
    }

    let path_low = engine.root.to_string_lossy().to_lowercase();
    if path_low.chars().any(|c| ('а'..='я').contains(&c)) {
        push("Cyrillic path", "warn", "engine path contains Cyrillic characters — move to C:\\zapret if bypass fails".into(), &mut checks);
    } else {
        push("Cyrillic path", "ok", "path is ASCII-safe".into(), &mut checks);
    }
    if std::env::var("OneDrive").is_ok() && path_low.contains(&std::env::var("OneDrive").unwrap_or_default().to_lowercase()) {
        push("OneDrive", "fail", "engine is installed inside a OneDrive folder".into(), &mut checks);
    } else {
        push("OneDrive", "ok", "not inside OneDrive".into(), &mut checks);
    }

    let has_sys = std::fs::read_dir(engine.bin())
        .map(|rd| rd.flatten().any(|e| e.path().extension().map(|x| x == "sys").unwrap_or(false)))
        .unwrap_or(false);
    if has_sys {
        push("WinDivert64.sys", "ok", "driver file present".into(), &mut checks);
    } else {
        push("WinDivert64.sys", "fail", "WinDivert64.sys not found in bin/".into(), &mut checks);
    }

    // Secure DNS (DoH)
    let (_, doh) = run("reg", &["query", r"HKLM\System\CurrentControlSet\Services\Dnscache\InterfaceSpecificParameters", "/s"]);
    let has_doh = doh.lines().any(|l| l.contains("DohFlags") && {
        let v = l.split_whitespace().last().unwrap_or("0x0");
        u32::from_str_radix(v.trim_start_matches("0x"), 16).unwrap_or(0) > 0
    });
    if has_doh { push("Secure DNS", "ok", "DoH configured".into(), &mut checks); }
    else { push("Secure DNS", "warn", "no DoH found — configure secure DNS to hide this warning".into(), &mut checks); }

    // Hosts file
    let hosts = std::env::var("SystemRoot").unwrap_or_else(|_| "C:\\Windows".to_string()) + "\\System32\\drivers\\etc\\hosts";
    let hosts_text = read_text(Path::new(&hosts));
    if hosts_text.to_lowercase().contains("youtube.com") || hosts_text.to_lowercase().contains("youtu.be") {
        push("Hosts file", "warn", "hosts file contains youtube entries — may break YouTube".into(), &mut checks);
    } else {
        push("Hosts file", "ok", "hosts file is clean".into(), &mut checks);
    }

    // Conflicting bypasses
    let conflicts: Vec<String> = ["GoodbyeDPI", "discordfix_zapret", "winws1", "winws2"]
        .iter().filter(|s| service_state(s).is_some()).map(|s| s.to_string()).collect();
    if !conflicts.is_empty() {
        push("Conflicting bypasses", "fail", format!("conflicting services found: {}", conflicts.join(", ")), &mut checks);
    } else {
        push("Conflicting bypasses", "ok", "no conflicting bypass services".into(), &mut checks);
    }

    match service_state("WinDivert") {
        Some(4) if !is_process_running("winws2.exe") =>
            push("WinDivert", "warn", "WinDivert is running while winws2.exe is not — possible conflict".into(), &mut checks),
        Some(s) => push("WinDivert", if s == 4 { "ok" } else { "warn" }, format!("WinDivert state: {}", service_state_name(s)), &mut checks),
        _ => push("WinDivert", "warn", "WinDivert service not present".into(), &mut checks),
    }

    checks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_console_handles_cp866() {
        // sc.exe/netsh on Russian Windows emit OEM cp866; make sure such bytes
        // decode back to readable Cyrillic instead of mojibake.
        let text = "[SC] Ошибка 1060: Указанная служба не установлена.";
        let enc = encoding_rs::Encoding::for_label(b"cp866").expect("cp866 available");
        let (bytes, _, _) = enc.encode(text);
        assert!(std::str::from_utf8(&bytes).is_err(), "test bytes must not be valid UTF-8");
        assert_eq!(decode_console(&bytes), text);
    }

    #[test]
    fn decode_console_passes_utf8_through() {
        assert_eq!(decode_console("привет\n".as_bytes()), "привет");
    }

    #[test]
    fn parse_winws_args_skips_blank_lines() {
        // The ported general*.bat files have an empty line right after the
        // `start ... ^` line; `for /f` in the original skips it, and the parse
        // must not stop there.
        let text = "@echo off\r\nstart \"x\" /min \"bin\\winws2.exe\" --wf-tcp-out=443 ^\r\n\r\n--lua-init=@\"..\\lua\\blobs.lua\" ^\r\n--template=i\r\n";
        let args = parse_winws_args(text).expect("parse ok");
        assert_eq!(args, "--chdir --wf-tcp-out=443 --lua-init=@\"..\\lua\\blobs.lua\" --template=i");
        assert!(!args.contains('^'), "carets must be stripped");
        assert!(args.contains("--chdir --wf"), "no stray quote after winws2.exe\"");
    }

    #[test]
    fn split_shell_args_drops_quotes_keeps_spaced_values() {
        // Quotes are grouping-only: path tokens lose their quotes (so Rust's
        // Command::args never has to escape them to \"), while a value that
        // contains spaces stays ONE token (--name=Domain Quic).
        let s = "--chdir --lua-init=@\"..\\lua\\blobs.lua\" --name=\"Domain Quic\" --new";
        let t = split_shell_args(s);
        assert_eq!(
            t,
            vec![
                "--chdir",
                "--lua-init=@..\\lua\\blobs.lua",
                "--name=Domain Quic",
                "--new",
            ]
        );
        assert!(t.iter().all(|a| !a.contains('"')), "no quote may survive");
    }

    #[test]
    fn split_shell_args_handles_ws_options_block() {
        // The YoutubeWSOptions value carries two quoted --lua-init=@ paths;
        // both must come out as clean single tokens.
        let s = "--wf-tcp-empty=1 --ipcache-hostname=1 --lua-init=@\"..\\lua\\wssize-compensate.lua\" --lua-init=@\"..\\lua\\wssize-retry.lua\"";
        let t = split_shell_args(s);
        assert_eq!(
            t,
            vec![
                "--wf-tcp-empty=1",
                "--ipcache-hostname=1",
                "--lua-init=@..\\lua\\wssize-compensate.lua",
                "--lua-init=@..\\lua\\wssize-retry.lua",
            ]
        );
    }

    #[test]
    fn real_general_bat_tokenizes_clean() {
        // End-to-end against the shipped engine file: the parsed args, once
        // shell-tokenized, must contain no quote characters (so Rust never
        // has to escape them) and keep the spaced --name values intact.
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine/general.bat");
        if !path.exists() { return; } // engine not checked out next to the app
        let text = read_text(&path);
        let raw = parse_winws_args(&text).expect("parse general.bat");
        let resolved = raw.replace("%LUA%", "..\\lua\\").replace("%LISTS%", "..\\lists\\");
        let tokens = split_shell_args(&resolved);
        assert!(tokens.iter().all(|t| !t.contains('"')), "tokens must be quote-free");
        assert!(tokens.iter().any(|t| t == "--chdir"));
        assert!(tokens.iter().any(|t| t == "--lua-init=@..\\lua\\blobs.lua"));
        assert!(tokens.iter().any(|t| t.starts_with("--name=")), "name args preserved");
    }

    #[test]
    fn standalone_strategy_marker_roundtrip() {
        // The standalone strategy is shown in the UI only while winws2 runs, so
        // the marker file must write / read / clear cleanly.
        let dir = std::env::temp_dir().join(format!("lzv_marker_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("utils")).unwrap();
        let e = Engine::new(dir.clone());
        assert_eq!(e.read_standalone_strategy(), "");
        e.write_standalone_strategy("general (ALT)");
        assert_eq!(e.read_standalone_strategy(), "general (ALT)");
        e.clear_standalone_strategy();
        assert_eq!(e.read_standalone_strategy(), "");
        assert!(!e.standalone_strategy_file().exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
