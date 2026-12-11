use aethravox_core::PlaygroundFileDto;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaygroundMode {
    WebLive,
    RustProject,
    MultiFile,
}

impl PlaygroundMode {
    pub fn as_api_str(self) -> &'static str {
        match self {
            PlaygroundMode::WebLive => "web",
            PlaygroundMode::RustProject => "rust",
            PlaygroundMode::MultiFile => "multi",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            PlaygroundMode::WebLive => "Web en vivo",
            PlaygroundMode::RustProject => "Rust Multi-Archivo",
            PlaygroundMode::MultiFile => "Proyecto Libre",
        }
    }
}

pub fn default_rust_files() -> Vec<PlaygroundFileDto> {
    vec![
        PlaygroundFileDto {
            path: "Cargo.toml".into(),
            content: "[package]\nname = \"aethravox_app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n".into(),
        },
        PlaygroundFileDto {
            path: "src/main.rs".into(),
            content: "mod app;\n\nfn main() {\n    app::run();\n}\n".into(),
        },
        PlaygroundFileDto {
            path: "src/app.rs".into(),
            content: "pub fn run() {\n    println!(\"¡Hola desde Aethravox Rust Playground!\");\n}\n".into(),
        },
    ]
}

pub fn sanitize_rel_path(raw: &str) -> Option<String> {
    let norm = raw.trim().replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in norm.split('/') {
        let s = seg.trim();
        if s.is_empty() || s == "." {
            continue;
        }
        if s == ".." || s.contains(':') || s.contains('\0') {
            return None;
        }
        parts.push(s);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

#[derive(Debug, Clone)]
pub struct CargoStatus {
    pub available: bool,
    pub version: String,
    pub cargo_bin: String,
}

impl Default for CargoStatus {
    fn default() -> Self {
        Self {
            available: false,
            version: String::new(),
            cargo_bin: "cargo".into(),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod fs_imp {
    use super::sanitize_rel_path;
    use aethravox_core::PlaygroundFileDto;
    use std::path::{Path, PathBuf};

    pub fn default_workspace_dir() -> String {
        #[cfg(target_os = "android")]
        {
            if let Some(dir) = crate::notify::get_playground_dir() {
                return PathBuf::from(dir)
                    .join("mi_proyecto_rust")
                    .to_string_lossy()
                    .to_string();
            }
        }
        let home = if cfg!(target_os = "windows") {
            std::env::var_os("USERPROFILE").map(PathBuf::from)
        } else {
            std::env::var_os("HOME").map(PathBuf::from)
        };
        home.unwrap_or_else(|| PathBuf::from("."))
            .join("AethravoxProjects")
            .join("mi_proyecto_rust")
            .to_string_lossy()
            .to_string()
    }

    pub fn save_files_to_dir(dir: &str, files: &[PlaygroundFileDto]) -> Result<usize, String> {
        let root = PathBuf::from(dir.trim());
        if dir.trim().is_empty() {
            return Err("La ruta de la carpeta está vacía.".into());
        }
        std::fs::create_dir_all(&root).map_err(|e| format!("No se pudo crear carpeta: {e}"))?;
        let mut count = 0usize;
        for f in files {
            let Some(rel) = sanitize_rel_path(&f.path) else {
                continue;
            };
            let full = root.join(&rel);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Error creando subcarpeta para {rel}: {e}"))?;
            }
            std::fs::write(&full, f.content.as_bytes())
                .map_err(|e| format!("Error escribiendo {rel}: {e}"))?;
            count += 1;
        }
        Ok(count)
    }

    fn walk_dir(base: &Path, cur: &Path, out: &mut Vec<PlaygroundFileDto>, depth: usize) {
        if depth > 4 || out.len() >= 40 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(cur) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name == "target" || name == ".git" || name == "node_modules" || name.starts_with('.') {
                continue;
            }
            if path.is_dir() {
                walk_dir(base, &path, out, depth + 1);
            } else if path.is_file() {
                let Ok(meta) = entry.metadata() else {
                    continue;
                };
                if meta.len() > 260_000 {
                    continue;
                }
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if let Ok(rel) = path.strip_prefix(base) {
                        let rel_str = rel.to_string_lossy().replace('\\', "/");
                        out.push(PlaygroundFileDto {
                            path: rel_str,
                            content,
                        });
                    }
                }
            }
        }
    }

    pub fn load_files_from_dir(dir: &str) -> Result<Vec<PlaygroundFileDto>, String> {
        let root = PathBuf::from(dir.trim());
        if !root.exists() {
            return Err("La carpeta seleccionada no existe.".into());
        }
        let mut out = Vec::new();
        walk_dir(&root, &root, &mut out, 0);
        if out.is_empty() {
            return Err("No se encontraron archivos de texto en esa carpeta.".into());
        }
        out.sort_by(|a, b| {
            let rank = |p: &str| match p {
                "Cargo.toml" => 0,
                "src/main.rs" => 1,
                "index.html" => 2,
                _ => 3,
            };
            rank(&a.path).cmp(&rank(&b.path)).then_with(|| a.path.cmp(&b.path))
        });
        Ok(out)
    }
}

#[cfg(target_arch = "wasm32")]
mod fs_imp {
    use aethravox_core::PlaygroundFileDto;

    pub fn default_workspace_dir() -> String {
        String::new()
    }

    pub fn save_files_to_dir(_dir: &str, _files: &[PlaygroundFileDto]) -> Result<usize, String> {
        Err("En Web WASM usa la versión /playground del navegador para acceso directo a carpeta.".into())
    }

    pub fn load_files_from_dir(_dir: &str) -> Result<Vec<PlaygroundFileDto>, String> {
        Err("Carga desde carpeta no disponible en WASM.".into())
    }
}

pub use fs_imp::{default_workspace_dir, load_files_from_dir, save_files_to_dir};

#[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
mod runner_imp {
    use super::CargoStatus;
    use std::io::{BufRead, BufReader};
    use std::path::PathBuf;
    use std::process::{Command, Stdio};
    use std::sync::{Arc, Mutex};

    #[derive(Default)]
    struct RunnerInner {
        running: bool,
        log: String,
        last_exit_code: Option<i32>,
        pid: Option<u32>,
    }

    #[derive(Clone, Default)]
    pub struct CommandRunnerHandle {
        inner: Arc<Mutex<RunnerInner>>,
    }

    impl CommandRunnerHandle {
        pub fn is_running(&self) -> bool {
            self.inner.lock().map(|g| g.running).unwrap_or(false)
        }

        pub fn log_text(&self) -> String {
            self.inner.lock().map(|g| g.log.clone()).unwrap_or_default()
        }

        pub fn last_exit_code(&self) -> Option<i32> {
            self.inner.lock().ok().and_then(|g| g.last_exit_code)
        }

        pub fn clear(&self) {
            if let Ok(mut g) = self.inner.lock() {
                g.log.clear();
                g.last_exit_code = None;
            }
        }

        pub fn stop(&self) {
            let pid = {
                let Ok(mut g) = self.inner.lock() else { return };
                g.log.push_str("\n⏹ Deteniendo proceso...\n");
                g.pid.take()
            };
            if let Some(pid) = pid {
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("taskkill")
                        .args(["/F", "/T", "/PID", &pid.to_string()])
                        .output();
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let _ = Command::new("kill").args(["-9", &pid.to_string()]).output();
                }
            }
        }

        pub fn run_cargo(
            &self,
            ctx: egui::Context,
            cargo_bin: String,
            dir: String,
            subcommand: &str,
        ) {
            let sub = subcommand.to_string();
            {
                let Ok(mut g) = self.inner.lock() else { return };
                if g.running {
                    return;
                }
                g.running = true;
                g.last_exit_code = None;
                g.log = format!("$ cargo {sub}  (en {dir})\n\n");
            }
            ctx.request_repaint();

            let inner = self.inner.clone();
            std::thread::spawn(move || {
                let args: Vec<&str> = sub.split_whitespace().collect();
                let child = Command::new(&cargo_bin)
                    .args(&args)
                    .current_dir(&dir)
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .spawn();

                match child {
                    Ok(mut child) => {
                        if let Ok(mut g) = inner.lock() {
                            g.pid = Some(child.id());
                        }
                        let stdout = child.stdout.take();
                        let stderr = child.stderr.take();

                        let inner_out = inner.clone();
                        let ctx_out = ctx.clone();
                        let t_out = std::thread::spawn(move || {
                            if let Some(out) = stdout {
                                let reader = BufReader::new(out);
                                for line in reader.lines() {
                                    let Ok(line) = line else { break };
                                    if let Ok(mut g) = inner_out.lock() {
                                        g.log.push_str(&line);
                                        g.log.push('\n');
                                    }
                                    ctx_out.request_repaint();
                                }
                            }
                        });

                        let inner_err = inner.clone();
                        let ctx_err = ctx.clone();
                        let t_err = std::thread::spawn(move || {
                            if let Some(err) = stderr {
                                let reader = BufReader::new(err);
                                for line in reader.lines() {
                                    let Ok(line) = line else { break };
                                    if let Ok(mut g) = inner_err.lock() {
                                        g.log.push_str(&line);
                                        g.log.push('\n');
                                    }
                                    ctx_err.request_repaint();
                                }
                            }
                        });

                        let status = child.wait();
                        let _ = t_out.join();
                        let _ = t_err.join();
                        let code = status.ok().and_then(|s| s.code()).unwrap_or(-1);
                        if let Ok(mut g) = inner.lock() {
                            g.pid = None;
                            g.running = false;
                            g.last_exit_code = Some(code);
                            if code == 0 {
                                g.log.push_str("\n✅ Finalizado correctamente (código 0).\n");
                            } else {
                                g.log.push_str(&format!("\n❌ Finalizado con errores (código {code}).\n"));
                            }
                        }
                    }
                    Err(e) => {
                        if let Ok(mut g) = inner.lock() {
                            g.running = false;
                            g.last_exit_code = Some(-1);
                            g.log.push_str(&format!("❌ No se pudo ejecutar '{cargo_bin}': {e}\n"));
                        }
                    }
                }
                ctx.request_repaint();
            });
        }

        pub fn install_rustup(&self, ctx: egui::Context) {
            {
                let Ok(mut g) = self.inner.lock() else { return };
                if g.running {
                    return;
                }
                g.running = true;
                g.last_exit_code = None;
                g.log = "⬇ Instalando Rust (rustup) localmente...\n".into();
            }
            ctx.request_repaint();

            let inner = self.inner.clone();
            std::thread::spawn(move || {
                #[cfg(target_os = "windows")]
                let res = Command::new("winget")
                    .args(["install", "--id", "Rustlang.Rustup", "-e", "--accept-package-agreements", "--accept-source-agreements"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .output();

                #[cfg(not(target_os = "windows"))]
                let res = Command::new("sh")
                    .args(["-c", "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"])
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped())
                    .output();

                match res {
                    Ok(out) => {
                        let code = out.status.code().unwrap_or(-1);
                        let stdout_txt = String::from_utf8_lossy(&out.stdout);
                        let stderr_txt = String::from_utf8_lossy(&out.stderr);
                        if let Ok(mut g) = inner.lock() {
                            g.running = false;
                            g.last_exit_code = Some(code);
                            g.log.push_str(&stdout_txt);
                            if !stderr_txt.trim().is_empty() {
                                g.log.push('\n');
                                g.log.push_str(&stderr_txt);
                            }
                            if code == 0 {
                                g.log.push_str("\n✅ Rustup instalado. Pulsa 'Detectar Cargo' para comenzar.\n");
                            } else {
                                g.log.push_str("\n⚠️ Si falló la instalación automática, visita https://rustup.rs\n");
                            }
                        }
                    }
                    Err(e) => {
                        if let Ok(mut g) = inner.lock() {
                            g.running = false;
                            g.last_exit_code = Some(-1);
                            g.log.push_str(&format!("❌ Error lanzando instalador: {e}\nVisita https://rustup.rs\n"));
                        }
                    }
                }
                ctx.request_repaint();
            });
        }
    }

    pub fn detect_cargo() -> CargoStatus {
        let mut candidates: Vec<PathBuf> = vec![PathBuf::from("cargo")];
        if cfg!(target_os = "windows") {
            if let Some(home) = std::env::var_os("USERPROFILE") {
                candidates.push(PathBuf::from(home).join(".cargo").join("bin").join("cargo.exe"));
            }
        } else if let Some(home) = std::env::var_os("HOME") {
            candidates.push(PathBuf::from(home).join(".cargo").join("bin").join("cargo"));
        }

        for cand in candidates {
            if let Ok(out) = Command::new(&cand).arg("--version").output() {
                if out.status.success() {
                    let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    return CargoStatus {
                        available: true,
                        version: ver,
                        cargo_bin: cand.to_string_lossy().to_string(),
                    };
                }
            }
        }
        CargoStatus::default()
    }

    pub fn pick_folder_dialog(initial: &str) -> Option<String> {
        #[cfg(target_os = "windows")]
        {
            let ps_script = "Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.FolderBrowserDialog; if ($d.ShowDialog() -eq 'OK') { Write-Output $d.SelectedPath }";
            if let Ok(out) = Command::new("powershell")
                .args(["-NoProfile", "-Command", ps_script])
                .output()
            {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path.is_empty() {
                    return Some(path);
                }
            }
            let _ = initial;
            None
        }
        #[cfg(target_os = "macos")]
        {
            let _ = initial;
            if let Ok(out) = Command::new("osascript")
                .args(["-e", "POSIX path of (choose folder with prompt \"Elige carpeta para Aris Playground\")"])
                .output()
            {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path.is_empty() {
                    return Some(path);
                }
            }
            None
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            if let Ok(out) = Command::new("zenity")
                .args(["--file-selection", "--directory", "--title=Carpeta para Aris Playground"])
                .output()
            {
                if out.status.success() {
                    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !path.is_empty() {
                        return Some(path);
                    }
                }
            }
            if let Ok(out) = Command::new("kdialog")
                .args(["--getexistingdirectory", initial])
                .output()
            {
                if out.status.success() {
                    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !path.is_empty() {
                        return Some(path);
                    }
                }
            }
            None
        }
    }

    pub fn open_folder_in_os(path: &str) {
        let p = path.trim();
        if p.is_empty() {
            return;
        }
        let _ = std::fs::create_dir_all(p);
        #[cfg(target_os = "windows")]
        let _ = Command::new("explorer").arg(p).spawn();
        #[cfg(target_os = "macos")]
        let _ = Command::new("open").arg(p).spawn();
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let _ = Command::new("xdg-open").arg(p).spawn();
    }

    pub fn desktop_compiler_supported() -> bool {
        true
    }
}

#[cfg(any(target_arch = "wasm32", target_os = "android"))]
mod runner_imp {
    use super::CargoStatus;

    #[derive(Clone, Default)]
    pub struct CommandRunnerHandle;

    impl CommandRunnerHandle {
        pub fn is_running(&self) -> bool { false }
        pub fn log_text(&self) -> String { String::new() }
        pub fn last_exit_code(&self) -> Option<i32> { None }
        pub fn clear(&self) {}
        pub fn stop(&self) {}
        pub fn run_cargo(&self, _ctx: egui::Context, _cargo_bin: String, _dir: String, _sub: &str) {}
        pub fn install_rustup(&self, _ctx: egui::Context) {}
    }

    pub fn detect_cargo() -> CargoStatus {
        CargoStatus::default()
    }

    pub fn pick_folder_dialog(_initial: &str) -> Option<String> {
        None
    }

    pub fn open_folder_in_os(_path: &str) {}

    pub fn desktop_compiler_supported() -> bool {
        false
    }
}

pub use runner_imp::{
    desktop_compiler_supported, detect_cargo, open_folder_in_os, pick_folder_dialog,
    CommandRunnerHandle,
};
