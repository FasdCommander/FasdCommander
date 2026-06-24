use eframe::egui;
use egui::{Color32, RichText, Key, Context, Ui, Vec2, Stroke, Rounding};
use serde::{Serialize, Deserialize};
use std::path::{Path, PathBuf};
use std::fs;
use std::time::SystemTime;
use std::collections::HashSet;
use std::sync::mpsc::{Sender, Receiver, channel};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum AppTheme {
    Light,
    Dark,
    TotalClassic,
    ScreenshotBlue,
    Norton,
}

impl AppTheme {
    fn label(&self) -> &'static str {
        match self {
            AppTheme::Light => "Светлая (FasdCommander)",
            AppTheme::Dark => "Тёмная (FasdCommander)",
            AppTheme::TotalClassic => "Classic style",
            AppTheme::ScreenshotBlue => "Total Commander 9.0",
            AppTheme::Norton => "Norton Commander",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum FontChoice {
    Proportional,
    Monospace,
    Compact,
    Large,
}

impl FontChoice {
    fn label(&self) -> &'static str {
        match self {
            FontChoice::Proportional => "Обычный (Proportional)",
            FontChoice::Monospace => "Моноширинный (Monospace)",
            FontChoice::Compact => "Компактный (мелкий)",
            FontChoice::Large => "Крупный (для слабого зрения)",
        }
    }
    fn base_size(&self) -> f32 {
        match self {
            FontChoice::Proportional => 14.0,
            FontChoice::Monospace => 14.0,
            FontChoice::Compact => 11.0,
            FontChoice::Large => 18.0,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize)]
struct VisibleColumns {
    ext: bool,
    size: bool,
    date: bool,
    attr: bool,
}

impl Default for VisibleColumns {
    fn default() -> Self {
        VisibleColumns { ext: true, size: true, date: true, attr: false }
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct AppConfig {
    theme: AppTheme,
    left_path: String,
    right_path: String,
    first_run_done: bool,
    favorites: Vec<String>,
    font_choice: FontChoice,
    font_scale: f32,
    quick_slots: [Option<String>; 9],
    columns: VisibleColumns,
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            theme: AppTheme::Dark,
            left_path: default_left_path(),
            right_path: default_right_path(),
            first_run_done: false,
            favorites: Vec::new(),
            font_choice: FontChoice::Proportional,
            font_scale: 1.0,
            quick_slots: [None, None, None, None, None, None, None, None, None],
            columns: VisibleColumns::default(),
        }
    }
}

#[cfg(target_os = "windows")]
fn default_left_path() -> String {
    "C:\\".to_string()
}

#[cfg(target_os = "windows")]
fn default_right_path() -> String {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "C:\\Users".to_string())
}

#[cfg(not(target_os = "windows"))]
fn default_left_path() -> String {
    "/".to_string()
}

#[cfg(not(target_os = "windows"))]
fn default_right_path() -> String {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|| "/home".to_string())
}

fn config_dir() -> PathBuf {
    if let Some(cfg) = dirs::config_dir() {
        cfg.join("fasdcommander")
    } else {
        PathBuf::from(".")
    }
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(text) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&text) {
            return cfg;
        }
    }
    AppConfig::default()
}

fn save_config(cfg: &AppConfig) {
    let dir = config_dir();
    let _ = fs::create_dir_all(&dir);
    if let Ok(text) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(config_path(), text);
    }
}

fn apply_theme_and_font(ctx: &Context, theme: AppTheme, font: FontChoice, scale: f32) {
    let visuals = match theme {
        AppTheme::Light => egui::Visuals::light(),
        AppTheme::Dark => egui::Visuals::dark(),
        AppTheme::TotalClassic => {
            let mut v = egui::Visuals::dark();
            let blue = Color32::from_rgb(0, 0, 168);
            let blue_dark = Color32::from_rgb(0, 0, 120);
            let yellow = Color32::from_rgb(255, 255, 90);
            let cyan = Color32::from_rgb(80, 230, 230);
            let grey = Color32::from_rgb(192, 192, 192);

            v.window_fill = blue;
            v.panel_fill = blue;
            v.faint_bg_color = blue_dark;
            v.extreme_bg_color = blue_dark;
            v.code_bg_color = blue_dark;
            v.hyperlink_color = cyan;
            v.text_cursor.stroke = Stroke::new(2.0, yellow);
            v.selection.bg_fill = cyan;
            v.selection.stroke = Stroke::new(1.0, Color32::BLACK);

            v.widgets.noninteractive.bg_fill = blue;
            v.widgets.noninteractive.weak_bg_fill = blue;
            v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, yellow);
            v.widgets.inactive.bg_fill = blue_dark;
            v.widgets.inactive.weak_bg_fill = blue_dark;
            v.widgets.inactive.fg_stroke = Stroke::new(1.0, grey);
            v.widgets.hovered.bg_fill = cyan;
            v.widgets.hovered.weak_bg_fill = cyan;
            v.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::BLACK);
            v.widgets.active.bg_fill = grey;
            v.widgets.active.weak_bg_fill = grey;
            v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::BLACK);
            v.widgets.open.bg_fill = blue_dark;
            v.widgets.open.fg_stroke = Stroke::new(1.0, yellow);

            v.window_stroke = Stroke::new(1.5, grey);
            v.window_rounding = Rounding::ZERO;
            v.menu_rounding = Rounding::ZERO;
            v.widgets.noninteractive.rounding = Rounding::ZERO;
            v.widgets.inactive.rounding = Rounding::ZERO;
            v.widgets.active.rounding = Rounding::ZERO;
            v.widgets.hovered.rounding = Rounding::ZERO;
            v.widgets.open.rounding = Rounding::ZERO;
            v
        }
        AppTheme::ScreenshotBlue => {
            let mut v = egui::Visuals::light();
            let panel_grey = Color32::from_rgb(236, 236, 240);
            let header_blue = Color32::from_rgb(70, 110, 175);
            let list_white = Color32::from_rgb(255, 255, 255);
            let select_blue = Color32::from_rgb(150, 190, 245);
            let dark_text = Color32::from_rgb(20, 20, 20);

            v.window_fill = panel_grey;
            v.panel_fill = panel_grey;
            v.faint_bg_color = list_white;
            v.extreme_bg_color = list_white;
            v.code_bg_color = list_white;
            v.hyperlink_color = Color32::from_rgb(20, 80, 180);
            v.selection.bg_fill = select_blue;
            v.selection.stroke = Stroke::new(1.0, dark_text);

            v.widgets.noninteractive.bg_fill = panel_grey;
            v.widgets.noninteractive.weak_bg_fill = list_white;
            v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, dark_text);
            v.widgets.inactive.bg_fill = header_blue;
            v.widgets.inactive.weak_bg_fill = header_blue;
            v.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::WHITE);
            v.widgets.hovered.bg_fill = select_blue;
            v.widgets.hovered.fg_stroke = Stroke::new(1.0, dark_text);
            v.widgets.active.bg_fill = select_blue;
            v.widgets.active.fg_stroke = Stroke::new(1.0, dark_text);
            v.window_rounding = Rounding::same(2.0);
            v
        }
        AppTheme::Norton => {
            let mut v = egui::Visuals::dark();
            let black = Color32::from_rgb(0, 0, 0);
            let nc_grey = Color32::from_rgb(170, 170, 170);
            let nc_white = Color32::from_rgb(230, 230, 230);
            let nc_cyan = Color32::from_rgb(0, 200, 200);

            v.window_fill = black;
            v.panel_fill = black;
            v.faint_bg_color = Color32::from_rgb(20, 20, 20);
            v.extreme_bg_color = black;
            v.code_bg_color = black;
            v.hyperlink_color = nc_cyan;
            v.selection.bg_fill = nc_cyan;
            v.selection.stroke = Stroke::new(1.0, Color32::BLACK);

            v.widgets.noninteractive.bg_fill = black;
            v.widgets.noninteractive.weak_bg_fill = black;
            v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, nc_white);
            v.widgets.inactive.bg_fill = Color32::from_rgb(30, 30, 30);
            v.widgets.inactive.weak_bg_fill = Color32::from_rgb(30, 30, 30);
            v.widgets.inactive.fg_stroke = Stroke::new(1.0, nc_grey);
            v.widgets.hovered.bg_fill = nc_cyan;
            v.widgets.hovered.fg_stroke = Stroke::new(1.0, Color32::BLACK);
            v.widgets.active.bg_fill = nc_cyan;
            v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::BLACK);
            v.window_rounding = Rounding::ZERO;
            v.widgets.noninteractive.rounding = Rounding::ZERO;
            v.widgets.inactive.rounding = Rounding::ZERO;
            v.widgets.active.rounding = Rounding::ZERO;
            v.widgets.hovered.rounding = Rounding::ZERO;
            v
        }
    };
    ctx.set_visuals(visuals);

    let base = font.base_size() * scale;
    let family = match font {
        FontChoice::Monospace => egui::FontFamily::Monospace,
        _ => egui::FontFamily::Proportional,
    };
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(egui::TextStyle::Body, egui::FontId::new(base, family.clone()));
    style.text_styles.insert(egui::TextStyle::Button, egui::FontId::new(base, family.clone()));
    style.text_styles.insert(egui::TextStyle::Heading, egui::FontId::new(base * 1.5, family.clone()));
    style.text_styles.insert(egui::TextStyle::Small, egui::FontId::new(base * 0.8, family.clone()));
    style.text_styles.insert(egui::TextStyle::Monospace, egui::FontId::new(base, egui::FontFamily::Monospace));
    ctx.set_style(style);
}

#[derive(Clone, PartialEq, Eq)]
enum SortKey {
    Name,
    Ext,
    Size,
    Modified,
}

#[derive(Clone)]
struct FileEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
    size: u64,
    dir_size_computed: bool,
    modified: Option<SystemTime>,
    is_symlink: bool,
    readonly: bool,
}

fn ext_of(name: &str) -> String {
    Path::new(name)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

fn format_size(size: u64, is_dir: bool, dir_computed: bool) -> String {
    if is_dir && !dir_computed {
        return "<DIR>".to_string();
    }
    if size < 1024 {
        format!("{} B", size)
    } else if size < 1024 * 1024 {
        format!("{:.1} KB", size as f64 / 1024.0)
    } else if size < 1024 * 1024 * 1024 {
        format!("{:.1} MB", size as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", size as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}

fn format_modified(t: Option<SystemTime>) -> String {
    match t {
        Some(time) => match time.duration_since(SystemTime::UNIX_EPOCH) {
            Ok(d) => {
                let secs = d.as_secs() as i64;
                match chrono::DateTime::from_timestamp(secs, 0) {
                    Some(dt) => dt.format("%d.%m.%Y %H:%M").to_string(),
                    None => "-".to_string(),
                }
            }
            Err(_) => "-".to_string(),
        },
        None => "-".to_string(),
    }
}

fn hex_dump(bytes: &[u8], limit: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let take = bytes.len().min(limit);
    for chunk_start in (0..take).step_by(16) {
        let end = (chunk_start + 16).min(take);
        let chunk = &bytes[chunk_start..end];
        let mut hex_part = String::new();
        let mut ascii_part = String::new();
        for b in chunk {
            hex_part.push_str(&format!("{:02X} ", b));
            let ch = if *b >= 32 && *b < 127 { *b as char } else { '.' };
            ascii_part.push(ch);
        }
        lines.push(format!("{:08X}  {:<48}  {}", chunk_start, hex_part, ascii_part));
    }
    if bytes.len() > limit {
        lines.push(format!("... показаны первые {} из {} байт", limit, bytes.len()));
    }
    lines
}

fn dir_size_recursive(path: &Path, cancel: &AtomicBool) -> u64 {
    let mut total = 0u64;
    if cancel.load(Ordering::Relaxed) {
        return total;
    }
    if let Ok(read) = fs::read_dir(path) {
        for item in read.flatten() {
            if cancel.load(Ordering::Relaxed) {
                break;
            }
            if let Ok(meta) = item.metadata() {
                if meta.is_dir() {
                    total += dir_size_recursive(&item.path(), cancel);
                } else {
                    total += meta.len();
                }
            }
        }
    }
    total
}

#[cfg(target_os = "windows")]
fn list_drives() -> Vec<String> {
    let mut drives = Vec::new();
    for letter in b'A'..=b'Z' {
        let drive = format!("{}:\\", letter as char);
        if Path::new(&drive).exists() {
            drives.push(drive);
        }
    }
    drives
}

#[cfg(not(target_os = "windows"))]
fn list_drives() -> Vec<String> {
    let mut drives = vec!["/".to_string()];
    if let Some(home) = dirs::home_dir() {
        drives.push(home.to_string_lossy().to_string());
    }
    if let Ok(text) = fs::read_to_string("/proc/mounts") {
        for line in text.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                let mount_point = parts[1];
                let fs_type = parts[2];
                let is_pseudo = matches!(
                    fs_type,
                    "proc" | "sysfs" | "devtmpfs" | "tmpfs" | "cgroup" | "cgroup2"
                        | "devpts" | "securityfs" | "pstore" | "debugfs" | "mqueue"
                        | "hugetlbfs" | "fusectl" | "configfs" | "binfmt_misc"
                        | "autofs" | "tracefs" | "overlay" | "squashfs"
                );
                let interesting = mount_point.starts_with("/media")
                    || mount_point.starts_with("/mnt")
                    || mount_point.starts_with("/run/media")
                    || mount_point == "/boot"
                    || mount_point == "/home";
                if !is_pseudo && interesting {
                    let owned = mount_point.to_string();
                    if !drives.contains(&owned) {
                        drives.push(owned);
                    }
                }
            }
        }
    }
    drives.sort();
    drives.dedup();
    drives
}

#[cfg(unix)]
fn make_executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let meta = fs::metadata(path)?;
    let mut perms = meta.permissions();
    let mode = perms.mode();
    perms.set_mode(mode | 0o111);
    fs::set_permissions(path, perms)
}

#[cfg(windows)]
fn make_executable(path: &Path) -> std::io::Result<()> {
    let meta = fs::metadata(path)?;
    let mut perms = meta.permissions();
    perms.set_readonly(false);
    fs::set_permissions(path, perms)
}

#[cfg(unix)]
fn toggle_readonly(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let meta = fs::metadata(path)?;
    let mut perms = meta.permissions();
    let mode = perms.mode();
    if mode & 0o222 != 0 {
        perms.set_mode(mode & !0o222);
    } else {
        perms.set_mode(mode | 0o200);
    }
    fs::set_permissions(path, perms)
}

#[cfg(windows)]
fn toggle_readonly(path: &Path) -> std::io::Result<()> {
    let meta = fs::metadata(path)?;
    let mut perms = meta.permissions();
    let current = perms.readonly();
    perms.set_readonly(!current);
    fs::set_permissions(path, perms)
}

#[cfg(unix)]
fn is_readonly(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o222 == 0)
        .unwrap_or(false)
}

#[cfg(windows)]
fn is_readonly(path: &Path) -> bool {
    fs::metadata(path).map(|m| m.permissions().readonly()).unwrap_or(false)
}

#[derive(Clone, Copy, PartialEq)]
enum ConflictChoice {
    Replace,
    ReplaceAll,
    Skip,
    SkipAll,
    Rename,
}

#[derive(Clone, Copy, PartialEq)]
enum DeleteMode {
    ToTrash,
    Permanent,
}

fn copy_one_file(src: &Path, dst: &Path) -> std::io::Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(src, dst)?;
    Ok(())
}

fn collect_files_for_copy(src: &Path, dst_root: &Path, base: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> std::io::Result<()> {
    if src.is_dir() {
        let rel = src.strip_prefix(base).unwrap_or(src);
        let dst_dir = dst_root.join(rel);
        fs::create_dir_all(&dst_dir)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            collect_files_for_copy(&entry.path(), dst_root, base, out)?;
        }
    } else {
        let rel = src.strip_prefix(base).unwrap_or(src);
        let dst_file = dst_root.join(rel);
        out.push((src.to_path_buf(), dst_file));
    }
    Ok(())
}

fn delete_recursive_permanent(path: &Path) -> std::io::Result<()> {
    if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

fn delete_to_trash(path: &Path) -> std::io::Result<()> {
    match trash::delete(path) {
        Ok(()) => Ok(()),
        Err(e) => Err(std::io::Error::new(std::io::ErrorKind::Other, e.to_string())),
    }
}

fn unique_renamed_path(dst: &Path) -> PathBuf {
    let parent = dst.parent().unwrap_or(Path::new(""));
    let stem = dst.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let ext = dst.extension().map(|e| e.to_string_lossy().to_string());
    let mut counter = 1;
    loop {
        let candidate_name = match &ext {
            Some(e) => format!("{} ({}).{}", stem, counter, e),
            None => format!("{} ({})", stem, counter),
        };
        let candidate = parent.join(candidate_name);
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

enum WorkerMsg {
    Progress { current: u64, total: u64, current_file: String },
    ConflictAsk { src: PathBuf, dst: PathBuf },
    Done { message: String },
    Error { message: String },
    SearchResult { path: PathBuf },
    SearchDone,
    DirSizeResult { path: PathBuf, size: u64 },
    ChecksumResult { path: PathBuf, result: String },
}

enum WorkerCmd {
    ConflictAnswer(ConflictChoice),
    Cancel,
}

struct BackgroundJob {
    receiver: Receiver<WorkerMsg>,
    cmd_sender: Sender<WorkerCmd>,
    kind: JobKind,
    waiting_conflict: Option<(PathBuf, PathBuf)>,
    total: u64,
    current: u64,
    current_file: String,
    cancel_flag: Arc<AtomicBool>,
}

#[derive(Clone, Copy, PartialEq)]
enum JobKind {
    Copy,
    Move,
    Delete,
    Search,
    DirSize,
    BatchRename,
    Checksum,
}

fn spawn_copy_job(
    sources: Vec<PathBuf>,
    dest_dir: PathBuf,
    is_move: bool,
) -> BackgroundJob {
    let (tx, rx) = channel::<WorkerMsg>();
    let (cmd_tx, cmd_rx) = channel::<WorkerCmd>();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel_flag.clone();

    thread::spawn(move || {
        let mut all_pairs: Vec<(PathBuf, PathBuf)> = Vec::new();
        for src in &sources {
            if let Some(name) = src.file_name() {
                let dst = dest_dir.join(name);
                if src.is_dir() {
                    let _ = collect_files_for_copy(src, &dst, src, &mut all_pairs);
                } else {
                    all_pairs.push((src.clone(), dst));
                }
            }
        }

        let total = all_pairs.len() as u64;
        let mut done_count = 0u64;
        let mut replace_all = false;
        let mut skip_all = false;
        let mut errors: Vec<String> = Vec::new();

        for (src, dst) in all_pairs {
            if cancel_clone.load(Ordering::Relaxed) {
                let _ = tx.send(WorkerMsg::Error { message: "Операция отменена пользователем".to_string() });
                return;
            }
            let _ = tx.send(WorkerMsg::Progress {
                current: done_count,
                total,
                current_file: src.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            });

            let mut final_dst = dst.clone();
            if dst.exists() && !replace_all {
                if skip_all {
                    done_count += 1;
                    continue;
                }
                let _ = tx.send(WorkerMsg::ConflictAsk { src: src.clone(), dst: dst.clone() });
                let answer = cmd_rx.recv();
                match answer {
                    Ok(WorkerCmd::ConflictAnswer(choice)) => match choice {
                        ConflictChoice::Replace => {}
                        ConflictChoice::ReplaceAll => {
                            replace_all = true;
                        }
                        ConflictChoice::Skip => {
                            done_count += 1;
                            continue;
                        }
                        ConflictChoice::SkipAll => {
                            skip_all = true;
                            done_count += 1;
                            continue;
                        }
                        ConflictChoice::Rename => {
                            final_dst = unique_renamed_path(&dst);
                        }
                    },
                    Ok(WorkerCmd::Cancel) | Err(_) => {
                        let _ = tx.send(WorkerMsg::Error { message: "Операция отменена".to_string() });
                        return;
                    }
                }
            }

            if let Err(e) = copy_one_file(&src, &final_dst) {
                errors.push(format!("{}: {}", src.to_string_lossy(), e));
            }
            done_count += 1;
        }

        if is_move {
            for src in &sources {
                let _ = delete_recursive_permanent(src);
            }
        }

        if errors.is_empty() {
            let verb = if is_move { "Перемещено" } else { "Скопировано" };
            let _ = tx.send(WorkerMsg::Done { message: format!("{} файлов: {}", verb, total) });
        } else {
            let _ = tx.send(WorkerMsg::Error { message: errors.join("\n") });
        }
    });

    BackgroundJob {
        receiver: rx,
        cmd_sender: cmd_tx,
        kind: if is_move { JobKind::Move } else { JobKind::Copy },
        waiting_conflict: None,
        total: 0,
        current: 0,
        current_file: String::new(),
        cancel_flag,
    }
}

fn spawn_delete_job(paths: Vec<PathBuf>, mode: DeleteMode) -> BackgroundJob {
    let (tx, rx) = channel::<WorkerMsg>();
    let (cmd_tx, cmd_rx) = channel::<WorkerCmd>();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel_flag.clone();

    thread::spawn(move || {
        let _ = cmd_rx;
        let total = paths.len() as u64;
        let mut errors = Vec::new();
        for (i, p) in paths.iter().enumerate() {
            if cancel_clone.load(Ordering::Relaxed) {
                break;
            }
            let _ = tx.send(WorkerMsg::Progress {
                current: i as u64,
                total,
                current_file: p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            });
            let result = match mode {
                DeleteMode::ToTrash => delete_to_trash(p),
                DeleteMode::Permanent => delete_recursive_permanent(p),
            };
            if let Err(e) = result {
                errors.push(format!("{}: {}", p.to_string_lossy(), e));
            }
        }
        if errors.is_empty() {
            let _ = tx.send(WorkerMsg::Done { message: format!("Удалено объектов: {}", total) });
        } else {
            let _ = tx.send(WorkerMsg::Error { message: errors.join("\n") });
        }
    });

    BackgroundJob {
        receiver: rx,
        cmd_sender: cmd_tx,
        kind: JobKind::Delete,
        waiting_conflict: None,
        total: 0,
        current: 0,
        current_file: String::new(),
        cancel_flag,
    }
}

fn spawn_search_job(root: PathBuf, query: String) -> BackgroundJob {
    let (tx, rx) = channel::<WorkerMsg>();
    let (cmd_tx, cmd_rx) = channel::<WorkerCmd>();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel_flag.clone();

    thread::spawn(move || {
        let _ = cmd_rx;
        let query_lower = query.to_lowercase();
        let mut stack = vec![root];
        let mut found = 0u64;
        while let Some(dir) = stack.pop() {
            if cancel_clone.load(Ordering::Relaxed) {
                break;
            }
            if let Ok(read) = fs::read_dir(&dir) {
                for item in read.flatten() {
                    if cancel_clone.load(Ordering::Relaxed) {
                        break;
                    }
                    let name = item.file_name().to_string_lossy().to_lowercase();
                    if name.contains(&query_lower) {
                        found += 1;
                        let _ = tx.send(WorkerMsg::SearchResult { path: item.path() });
                    }
                    if let Ok(meta) = item.metadata() {
                        if meta.is_dir() {
                            stack.push(item.path());
                        }
                    }
                    if found >= 1000 {
                        break;
                    }
                }
            }
            if found >= 1000 {
                break;
            }
        }
        let _ = tx.send(WorkerMsg::SearchDone);
    });

    BackgroundJob {
        receiver: rx,
        cmd_sender: cmd_tx,
        kind: JobKind::Search,
        waiting_conflict: None,
        total: 0,
        current: 0,
        current_file: String::new(),
        cancel_flag,
    }
}

fn spawn_dir_size_job(path: PathBuf) -> BackgroundJob {
    let (tx, rx) = channel::<WorkerMsg>();
    let (cmd_tx, cmd_rx) = channel::<WorkerCmd>();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel_flag.clone();

    thread::spawn(move || {
        let _ = cmd_rx;
        let size = dir_size_recursive(&path, &cancel_clone);
        let _ = tx.send(WorkerMsg::DirSizeResult { path, size });
    });

    BackgroundJob {
        receiver: rx,
        cmd_sender: cmd_tx,
        kind: JobKind::DirSize,
        waiting_conflict: None,
        total: 0,
        current: 0,
        current_file: String::new(),
        cancel_flag,
    }
}

fn spawn_checksum_job(path: PathBuf, algo: ChecksumAlgo) -> BackgroundJob {
    let (tx, rx) = channel::<WorkerMsg>();
    let (cmd_tx, cmd_rx) = channel::<WorkerCmd>();
    let cancel_flag = Arc::new(AtomicBool::new(false));
    let cancel_clone = cancel_flag.clone();

    thread::spawn(move || {
        let _ = cmd_rx;
        let _ = &cancel_clone;
        match fs::read(&path) {
            Ok(bytes) => {
                let result = match algo {
                    ChecksumAlgo::Sha256 => sha256_hex(&bytes),
                    ChecksumAlgo::Md5 => md5_hex(&bytes),
                };
                let _ = tx.send(WorkerMsg::ChecksumResult { path, result });
            }
            Err(e) => {
                let _ = tx.send(WorkerMsg::Error { message: format!("Не удалось прочитать файл: {}", e) });
            }
        }
    });

    BackgroundJob {
        receiver: rx,
        cmd_sender: cmd_tx,
        kind: JobKind::Checksum,
        waiting_conflict: None,
        total: 0,
        current: 0,
        current_file: String::new(),
        cancel_flag,
    }
}

fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];

    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }

        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    h.iter().map(|x| format!("{:08x}", x)).collect::<Vec<_>>().join("")
}

fn md5_hex(data: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22,
        5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20, 5, 9, 14, 20,
        4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23,
        6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613, 0xfd469501,
        0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193, 0xa679438e, 0x49b40821,
        0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d, 0x02441453, 0xd8a1e681, 0xe7d3fbc8,
        0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed, 0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a,
        0xfffa3942, 0x8771f681, 0x6d9d6122, 0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70,
        0x289b7ec6, 0xeaa127fa, 0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665,
        0xf4292244, 0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb, 0xeb86d391,
    ];

    let mut a0: u32 = 0x67452301;
    let mut b0: u32 = 0xefcdab89;
    let mut c0: u32 = 0x98badcfe;
    let mut d0: u32 = 0x10325476;

    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    for chunk in msg.chunks(64) {
        let mut m = [0u32; 16];
        for i in 0..16 {
            m[i] = u32::from_le_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }

        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);

        for i in 0..64 {
            let (f, g): (u32, usize) = if i < 16 {
                ((b & c) | ((!b) & d), i)
            } else if i < 32 {
                ((d & b) | ((!d) & c), (5 * i + 1) % 16)
            } else if i < 48 {
                (b ^ c ^ d, (3 * i + 5) % 16)
            } else {
                (c ^ (b | (!d)), (7 * i) % 16)
            };

            let f = f.wrapping_add(a).wrapping_add(K[i]).wrapping_add(m[g]);
            a = d;
            d = c;
            c = b;
            b = b.wrapping_add(f.rotate_left(S[i]));
        }

        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }

    [a0, b0, c0, d0]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .map(|b| format!("{:02x}", b))
        .collect::<Vec<_>>()
        .join("")
}

#[derive(Clone)]
struct RenameRule {
    find: String,
    replace_with: String,
    use_regex: bool,
    add_counter: bool,
    counter_start: i64,
    counter_digits: usize,
}

fn apply_rename_rule(original_name: &str, rule: &RenameRule, index: i64) -> String {
    let stem = Path::new(original_name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| original_name.to_string());
    let ext = Path::new(original_name).extension().map(|e| e.to_string_lossy().to_string());

    let mut new_stem = if rule.use_regex {
        match regex::Regex::new(&rule.find) {
            Ok(re) => re.replace_all(&stem, rule.replace_with.as_str()).to_string(),
            Err(_) => stem.clone(),
        }
    } else if !rule.find.is_empty() {
        stem.replace(&rule.find, &rule.replace_with)
    } else {
        stem.clone()
    };

    if rule.add_counter {
        let counter_val = rule.counter_start + index;
        let counter_str = format!("{:0width$}", counter_val, width = rule.counter_digits);
        new_stem = format!("{}{}", new_stem, counter_str);
    }

    match ext {
        Some(e) => format!("{}.{}", new_stem, e),
        None => new_stem,
    }
}

#[derive(Clone)]
struct PanelState {
    current_path: PathBuf,
    entries: Vec<FileEntry>,
    selected: HashSet<usize>,
    cursor: usize,
    sort_key: SortKey,
    sort_desc: bool,
    show_hidden: bool,
    history_back: Vec<PathBuf>,
    history_forward: Vec<PathBuf>,
    quick_search: String,
    quick_search_active_until: Option<std::time::Instant>,
    compare_diff: HashSet<String>,
}

impl PanelState {
    fn new(path: PathBuf) -> Self {
        let mut p = PanelState {
            current_path: path,
            entries: Vec::new(),
            selected: HashSet::new(),
            cursor: 0,
            sort_key: SortKey::Name,
            sort_desc: false,
            show_hidden: false,
            history_back: Vec::new(),
            history_forward: Vec::new(),
            quick_search: String::new(),
            quick_search_active_until: None,
            compare_diff: HashSet::new(),
        };
        p.reload();
        p
    }

    fn reload(&mut self) {
        self.entries.clear();
        self.selected.clear();
        if self.current_path.parent().is_some() {
            let parent = self.current_path.parent().unwrap().to_path_buf();
            self.entries.push(FileEntry {
                name: "..".to_string(),
                path: parent,
                is_dir: true,
                size: 0,
                dir_size_computed: false,
                modified: None,
                is_symlink: false,
                readonly: false,
            });
        }
        if let Ok(read) = fs::read_dir(&self.current_path) {
            for item in read.flatten() {
                let fname = item.file_name().to_string_lossy().to_string();
                if !self.show_hidden && fname.starts_with('.') {
                    continue;
                }
                let meta = item.metadata().ok();
                let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
                let is_symlink = item.path().symlink_metadata()
                    .map(|m| m.file_type().is_symlink())
                    .unwrap_or(false);
                let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
                let modified = meta.as_ref().and_then(|m| m.modified().ok());
                let readonly = is_readonly(&item.path());
                self.entries.push(FileEntry {
                    name: fname,
                    path: item.path(),
                    is_dir,
                    size,
                    dir_size_computed: false,
                    modified,
                    is_symlink,
                    readonly,
                });
            }
        }
        self.apply_sort();
        if self.entries.is_empty() {
            self.cursor = 0;
        } else if self.cursor >= self.entries.len() {
            self.cursor = self.entries.len() - 1;
        }
    }

    fn apply_sort(&mut self) {
        let key = self.sort_key.clone();
        let desc = self.sort_desc;
        self.entries.sort_by(|a, b| {
            if a.name == ".." {
                return std::cmp::Ordering::Less;
            }
            if b.name == ".." {
                return std::cmp::Ordering::Greater;
            }
            let dir_cmp = b.is_dir.cmp(&a.is_dir);
            if dir_cmp != std::cmp::Ordering::Equal {
                return dir_cmp;
            }
            let ord = match key {
                SortKey::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                SortKey::Ext => ext_of(&a.name).cmp(&ext_of(&b.name)),
                SortKey::Size => a.size.cmp(&b.size),
                SortKey::Modified => a.modified.cmp(&b.modified),
            };
            if desc { ord.reverse() } else { ord }
        });
    }

    fn navigate_into(&mut self, idx: usize) {
        if let Some(entry) = self.entries.get(idx).cloned() {
            if entry.is_dir {
                self.history_back.push(self.current_path.clone());
                self.history_forward.clear();
                self.current_path = entry.path;
                self.cursor = 0;
                self.reload();
            }
        }
    }

    fn navigate_to(&mut self, path: PathBuf) {
        if path.exists() && path.is_dir() {
            self.history_back.push(self.current_path.clone());
            self.history_forward.clear();
            self.current_path = path;
            self.cursor = 0;
            self.reload();
        }
    }

    fn go_up(&mut self) {
        if let Some(parent) = self.current_path.parent() {
            let old = self.current_path.clone();
            self.history_back.push(old.clone());
            self.history_forward.clear();
            self.current_path = parent.to_path_buf();
            self.reload();
            if let Some(pos) = self.entries.iter().position(|e| e.path == old) {
                self.cursor = pos;
            }
        }
    }

    fn go_back(&mut self) {
        if let Some(prev) = self.history_back.pop() {
            self.history_forward.push(self.current_path.clone());
            self.current_path = prev;
            self.cursor = 0;
            self.reload();
        }
    }

    fn go_forward(&mut self) {
        if let Some(next) = self.history_forward.pop() {
            self.history_back.push(self.current_path.clone());
            self.current_path = next;
            self.cursor = 0;
            self.reload();
        }
    }

    fn selected_paths(&self) -> Vec<PathBuf> {
        if !self.selected.is_empty() {
            self.selected.iter()
                .filter_map(|i| self.entries.get(*i))
                .filter(|e| e.name != "..")
                .map(|e| e.path.clone())
                .collect()
        } else if let Some(entry) = self.entries.get(self.cursor) {
            if entry.name != ".." {
                vec![entry.path.clone()]
            } else {
                vec![]
            }
        } else {
            vec![]
        }
    }

    fn quick_search_feed(&mut self, ch: char) {
        let now = std::time::Instant::now();
        let expired = self.quick_search_active_until.map(|t| now > t).unwrap_or(true);
        if expired {
            self.quick_search.clear();
        }
        self.quick_search.push(ch.to_ascii_lowercase());
        self.quick_search_active_until = Some(now + std::time::Duration::from_millis(900));
        let search = self.quick_search.clone();
        if let Some(pos) = self.entries.iter().position(|e| {
            e.name != ".." && e.name.to_lowercase().starts_with(&search)
        }) {
            self.cursor = pos;
        }
    }
}

#[derive(Clone)]
struct TabState {
    panel: PanelState,
    label: String,
}

#[derive(Clone)]
struct PanelGroup {
    tabs: Vec<TabState>,
    active_tab: usize,
}

impl PanelGroup {
    fn new(path: PathBuf) -> Self {
        let panel = PanelState::new(path);
        let label = panel.current_path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| panel.current_path.to_string_lossy().to_string());
        PanelGroup {
            tabs: vec![TabState { panel, label }],
            active_tab: 0,
        }
    }

    fn active(&self) -> &PanelState {
        &self.tabs[self.active_tab].panel
    }

    fn active_mut(&mut self) -> &mut PanelState {
        &mut self.tabs[self.active_tab].panel
    }

    fn new_tab(&mut self) {
        let path = self.active().current_path.clone();
        let panel = PanelState::new(path);
        let label = panel.current_path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| panel.current_path.to_string_lossy().to_string());
        self.tabs.push(TabState { panel, label });
        self.active_tab = self.tabs.len() - 1;
    }

    fn close_tab(&mut self, idx: usize) {
        if self.tabs.len() > 1 {
            self.tabs.remove(idx);
            if self.active_tab >= self.tabs.len() {
                self.active_tab = self.tabs.len() - 1;
            }
        }
    }

    fn refresh_active_label(&mut self) {
        let path = self.active().current_path.clone();
        let label = path.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string_lossy().to_string());
        self.tabs[self.active_tab].label = label;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ActivePanel {
    Left,
    Right,
}

#[derive(Clone)]
enum ViewerKind {
    Text(String),
    Image,
    Hex(Vec<String>),
    Unsupported,
}

#[derive(Clone, Copy, PartialEq)]
enum ChecksumAlgo {
    Sha256,
    Md5,
}

#[derive(Clone)]
enum DialogState {
    None,
    FirstRun { theme: AppTheme, font: FontChoice, left: String, right: String },
    NewFolder { name: String },
    NewFile { name: String },
    Rename { old_path: PathBuf, new_name: String },
    DeleteConfirm { paths: Vec<PathBuf>, mode: DeleteMode },
    CopyConfirm { sources: Vec<PathBuf>, dest: String, is_move: bool },
    ConflictDialog { src: PathBuf, dst: PathBuf },
    Viewer { path: PathBuf, kind: ViewerKind },
    Editor { path: PathBuf, content: String, dirty: bool },
    ErrorMsg { message: String },
    About,
    GoToPath { text: String },
    SearchDialog { query: String, results: Vec<PathBuf>, searching: bool },
    Properties { path: PathBuf, size: u64, is_dir: bool, readonly: bool, modified: String },
    DriveSelect { which: ActivePanel },
    BatchRename { paths: Vec<PathBuf>, rule: RenameRule, preview: Vec<(String, String)> },
    Progress { message: String, current: u64, total: u64 },
    Favorites,
    Checksum { path: PathBuf, result: Option<String>, algo: ChecksumAlgo },
    Settings { theme: AppTheme, font: FontChoice, columns: VisibleColumns },
}

struct FasdApp {
    config: AppConfig,
    left: PanelGroup,
    right: PanelGroup,
    active: ActivePanel,
    dialog: DialogState,
    status_message: String,
    drives: Vec<String>,
    command_line: String,
    active_job: Option<BackgroundJob>,
}

impl FasdApp {
    fn new() -> Self {
        let config = load_config();
        let show_first_run = !config.first_run_done;
        let left_path = PathBuf::from(&config.left_path);
        let right_path = PathBuf::from(&config.right_path);
        let left_path = if left_path.exists() { left_path } else { PathBuf::from(default_left_path()) };
        let right_path = if right_path.exists() { right_path } else { PathBuf::from(default_right_path()) };
        FasdApp {
            left: PanelGroup::new(left_path),
            right: PanelGroup::new(right_path),
            active: ActivePanel::Left,
            dialog: if show_first_run {
                DialogState::FirstRun {
                    theme: config.theme,
                    font: config.font_choice,
                    left: config.left_path.clone(),
                    right: config.right_path.clone(),
                }
            } else {
                DialogState::None
            },
            status_message: "FasdCommander готов к работе".to_string(),
            drives: list_drives(),
            command_line: String::new(),
            active_job: None,
            config,
        }
    }

    fn active_group_mut(&mut self) -> &mut PanelGroup {
        match self.active {
            ActivePanel::Left => &mut self.left,
            ActivePanel::Right => &mut self.right,
        }
    }

    fn inactive_group_mut(&mut self) -> &mut PanelGroup {
        match self.active {
            ActivePanel::Left => &mut self.right,
            ActivePanel::Right => &mut self.left,
        }
    }

    fn active_panel_mut(&mut self) -> &mut PanelState {
        self.active_group_mut().active_mut()
    }

    fn swap_panels(&mut self) {
        std::mem::swap(&mut self.left, &mut self.right);
    }

    fn apply_theme(&self, ctx: &Context) {
        apply_theme_and_font(ctx, self.config.theme, self.config.font_choice, self.config.font_scale);
    }

    fn reload_both(&mut self) {
        for tab in &mut self.left.tabs {
            tab.panel.reload();
        }
        for tab in &mut self.right.tabs {
            tab.panel.reload();
        }
    }

    fn do_copy_or_move(&mut self, is_move: bool) {
        let sources = self.active_group_mut().active_mut().selected_paths();
        if sources.is_empty() {
            self.status_message = "Нет выбранных файлов".to_string();
            return;
        }
        let dest = self.inactive_group_mut().active().current_path.to_string_lossy().to_string();
        self.dialog = DialogState::CopyConfirm { sources, dest, is_move };
    }

    fn run_compare_panels(&mut self) {
        use std::collections::HashMap;
        let left_map: HashMap<String, (u64, Option<SystemTime>)> = self.left.active().entries.iter()
            .filter(|e| e.name != "..")
            .map(|e| (e.name.clone(), (e.size, e.modified)))
            .collect();
        let right_map: HashMap<String, (u64, Option<SystemTime>)> = self.right.active().entries.iter()
            .filter(|e| e.name != "..")
            .map(|e| (e.name.clone(), (e.size, e.modified)))
            .collect();

        let mut left_diff = HashSet::new();
        let mut right_diff = HashSet::new();

        for (name, (size, modified)) in &left_map {
            match right_map.get(name) {
                None => { left_diff.insert(name.clone()); }
                Some((rsize, rmod)) => {
                    if rsize != size || rmod != modified {
                        left_diff.insert(name.clone());
                        right_diff.insert(name.clone());
                    }
                }
            }
        }
        for name in right_map.keys() {
            if !left_map.contains_key(name) {
                right_diff.insert(name.clone());
            }
        }

        let left_count = left_diff.len();
        let right_count = right_diff.len();
        self.left.active_mut().compare_diff = left_diff;
        self.right.active_mut().compare_diff = right_diff;
        self.status_message = format!(
            "Сравнение папок: слева отличий {}, справа отличий {}",
            left_count, right_count
        );
    }

    fn current_entry_path(&self) -> Option<PathBuf> {
        let panel = match self.active {
            ActivePanel::Left => self.left.active(),
            ActivePanel::Right => self.right.active(),
        };
        panel.entries.get(panel.cursor).map(|e| e.path.clone())
    }

    fn start_rename(&mut self) {
        if let Some(path) = self.current_entry_path() {
            let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if name != ".." && !name.is_empty() {
                self.dialog = DialogState::Rename { old_path: path, new_name: name };
            }
        }
    }

    fn open_viewer(&mut self) {
        if let Some(path) = self.current_entry_path() {
            if !path.is_file() {
                return;
            }
            let ext = ext_of(&path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
            let is_image = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "tiff");
            if is_image {
                self.dialog = DialogState::Viewer { path, kind: ViewerKind::Image };
                return;
            }
            match fs::read_to_string(&path) {
                Ok(content) => {
                    self.dialog = DialogState::Viewer { path, kind: ViewerKind::Text(content) };
                }
                Err(_) => {
                    match fs::read(&path) {
                        Ok(bytes) => {
                            let lines = hex_dump(&bytes, 4096);
                            self.dialog = DialogState::Viewer { path, kind: ViewerKind::Hex(lines) };
                        }
                        Err(_) => {
                            self.dialog = DialogState::Viewer { path, kind: ViewerKind::Unsupported };
                        }
                    }
                }
            }
        }
    }

    fn open_editor(&mut self) {
        if let Some(path) = self.current_entry_path() {
            if path.is_file() {
                let content = fs::read_to_string(&path).unwrap_or_default();
                self.dialog = DialogState::Editor { path, content, dirty: false };
            } else if !path.exists() {
                self.dialog = DialogState::Editor { path, content: String::new(), dirty: false };
            }
        }
    }

    fn open_properties(&mut self) {
        if let Some(path) = self.current_entry_path() {
            let meta = fs::metadata(&path).ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            let size = meta.as_ref().map(|m| m.len()).unwrap_or(0);
            let readonly = is_readonly(&path);
            let modified = meta.as_ref().and_then(|m| m.modified().ok());
            self.dialog = DialogState::Properties {
                path: path.clone(),
                size,
                is_dir,
                readonly,
                modified: format_modified(modified),
            };
            if is_dir {
                self.active_job = Some(spawn_dir_size_job(path));
            }
        }
    }

    fn run_command_line(&mut self) {
        let cmd = self.command_line.trim().to_string();
        if cmd.is_empty() {
            return;
        }
        let cwd = self.active_panel_mut().current_path.clone();
        #[cfg(unix)]
        {
            let result = std::process::Command::new("sh")
                .arg("-c")
                .arg(&cmd)
                .current_dir(&cwd)
                .spawn();
            match result {
                Ok(_) => self.status_message = format!("Выполнено: {}", cmd),
                Err(e) => self.status_message = format!("Ошибка выполнения: {}", e),
            }
        }
        #[cfg(windows)]
        {
            let result = std::process::Command::new("cmd")
                .arg("/C")
                .arg(&cmd)
                .current_dir(&cwd)
                .spawn();
            match result {
                Ok(_) => self.status_message = format!("Выполнено: {}", cmd),
                Err(e) => self.status_message = format!("Ошибка выполнения: {}", e),
            }
        }
        self.command_line.clear();
    }

    fn open_terminal_at(&mut self, path: &Path) {
        let dir = if path.is_dir() { path.to_path_buf() } else { path.parent().map(|p| p.to_path_buf()).unwrap_or(path.to_path_buf()) };
        #[cfg(unix)]
        {
            let candidates: [(&str, &[&str]); 6] = [
                ("x-terminal-emulator", &[]),
                ("gnome-terminal", &[]),
                ("konsole", &[]),
                ("xfce4-terminal", &[]),
                ("alacritty", &[]),
                ("xterm", &[]),
            ];
            let mut launched = false;
            for (bin, _) in candidates {
                if std::process::Command::new(bin).current_dir(&dir).spawn().is_ok() {
                    launched = true;
                    break;
                }
            }
            if launched {
                self.status_message = format!("Терминал открыт в {}", dir.to_string_lossy());
            } else {
                self.status_message = "Не удалось найти установленный терминал".to_string();
            }
        }
        #[cfg(windows)]
        {
            let result = std::process::Command::new("cmd")
                .arg("/C")
                .arg("start")
                .arg("cmd")
                .current_dir(&dir)
                .spawn();
            match result {
                Ok(_) => self.status_message = format!("Терминал открыт в {}", dir.to_string_lossy()),
                Err(e) => self.status_message = format!("Ошибка открытия терминала: {}", e),
            }
        }
    }

    fn toggle_favorite(&mut self) {
        let path = self.active_panel_mut().current_path.to_string_lossy().to_string();
        if let Some(pos) = self.config.favorites.iter().position(|f| f == &path) {
            self.config.favorites.remove(pos);
            self.status_message = "Удалено из избранного".to_string();
        } else {
            self.config.favorites.push(path);
            self.status_message = "Добавлено в избранное".to_string();
        }
        save_config(&self.config);
    }
}

impl FasdApp {
    fn poll_active_job(&mut self, ctx: &Context) {
        let mut clear_job = false;
        let mut new_search_results: Vec<PathBuf> = Vec::new();
        let mut search_finished = false;
        let mut dir_size_result: Option<(PathBuf, u64)> = None;
        let mut conflict_to_show: Option<(PathBuf, PathBuf)> = None;
        let mut progress_update: Option<(u64, u64, String)> = None;
        let mut done_msg: Option<String> = None;
        let mut err_msg: Option<String> = None;
        let mut checksum_result: Option<(PathBuf, String)> = None;

        if let Some(job) = &self.active_job {
            loop {
                match job.receiver.try_recv() {
                    Ok(WorkerMsg::Progress { current, total, current_file }) => {
                        progress_update = Some((current, total, current_file));
                    }
                    Ok(WorkerMsg::ConflictAsk { src, dst }) => {
                        conflict_to_show = Some((src, dst));
                        break;
                    }
                    Ok(WorkerMsg::Done { message }) => {
                        done_msg = Some(message);
                        clear_job = true;
                    }
                    Ok(WorkerMsg::Error { message }) => {
                        err_msg = Some(message);
                        clear_job = true;
                    }
                    Ok(WorkerMsg::SearchResult { path }) => {
                        new_search_results.push(path);
                    }
                    Ok(WorkerMsg::SearchDone) => {
                        search_finished = true;
                        clear_job = true;
                    }
                    Ok(WorkerMsg::DirSizeResult { path, size }) => {
                        dir_size_result = Some((path, size));
                        clear_job = true;
                    }
                    Ok(WorkerMsg::ChecksumResult { path, result }) => {
                        checksum_result = Some((path, result));
                        clear_job = true;
                    }
                    Err(_) => break,
                }
            }
        }

        if let Some((current, total, file)) = progress_update {
            self.dialog = DialogState::Progress {
                message: format!("Обработка: {}", file),
                current,
                total,
            };
        }

        if let Some((src, dst)) = conflict_to_show {
            self.dialog = DialogState::ConflictDialog { src, dst };
        }

        if !new_search_results.is_empty() || search_finished {
            if let DialogState::SearchDialog { query, mut results, .. } = self.dialog.clone() {
                results.extend(new_search_results);
                self.dialog = DialogState::SearchDialog {
                    query,
                    results,
                    searching: !search_finished,
                };
            }
        }

        if let Some((path, size)) = dir_size_result {
            if let DialogState::Properties { path: p, is_dir, readonly, modified, .. } = self.dialog.clone() {
                if p == path {
                    self.dialog = DialogState::Properties { path: p, size, is_dir, readonly, modified };
                }
            }
            for tab in self.left.tabs.iter_mut().chain(self.right.tabs.iter_mut()) {
                if let Some(entry) = tab.panel.entries.iter_mut().find(|e| e.path == path) {
                    entry.size = size;
                    entry.dir_size_computed = true;
                }
            }
        }

        if let Some((path, result)) = checksum_result {
            if let DialogState::Checksum { path: p, algo, .. } = self.dialog.clone() {
                if p == path {
                    self.dialog = DialogState::Checksum { path: p, result: Some(result), algo };
                }
            }
        }

        if let Some(msg) = done_msg {
            self.status_message = msg;
            self.dialog = DialogState::None;
            self.reload_both();
        }

        if let Some(msg) = err_msg {
            self.dialog = DialogState::ErrorMsg { message: msg };
            self.reload_both();
        }

        if clear_job {
            self.active_job = None;
        }

        if self.active_job.is_some() {
            ctx.request_repaint();
        }
    }

    fn resolve_conflict(&mut self, choice: ConflictChoice) {
        if let Some(job) = &self.active_job {
            let _ = job.cmd_sender.send(WorkerCmd::ConflictAnswer(choice));
        }
        self.dialog = DialogState::Progress { message: "Продолжение операции...".to_string(), current: 0, total: 0 };
    }

    fn cancel_active_job(&mut self) {
        if let Some(job) = &self.active_job {
            job.cancel_flag.store(true, Ordering::Relaxed);
            let _ = job.cmd_sender.send(WorkerCmd::Cancel);
        }
        self.active_job = None;
        self.dialog = DialogState::None;
    }
}

impl FasdApp {
    fn handle_zoom(&mut self, ctx: &Context) {
        let (scroll_delta, ctrl_held) = ctx.input(|i| (i.raw_scroll_delta.y, i.modifiers.ctrl));
        if ctrl_held && scroll_delta.abs() > 0.0 {
            let step = if scroll_delta > 0.0 { 0.05 } else { -0.05 };
            self.config.font_scale = (self.config.font_scale + step).clamp(0.6, 2.5);
            save_config(&self.config);
        }
        if ctrl_held && ctx.input(|i| i.key_pressed(Key::Num0)) {
            self.config.font_scale = 1.0;
            save_config(&self.config);
        }
    }
}

impl FasdApp {
    fn handle_global_keys(&mut self, ctx: &Context) {
        if !matches!(self.dialog, DialogState::None) {
            return;
        }
        let input = ctx.input(|i| i.clone());

        for event in &input.events {
            if let egui::Event::Text(text) = event {
                if let Some(ch) = text.chars().next() {
                    if ch.is_alphanumeric() && !input.modifiers.ctrl && !input.modifiers.alt {
                        self.active_panel_mut().quick_search_feed(ch);
                    }
                }
            }
        }

        if input.key_pressed(Key::Tab) {
            self.active = match self.active {
                ActivePanel::Left => ActivePanel::Right,
                ActivePanel::Right => ActivePanel::Left,
            };
        }

        if input.modifiers.ctrl && input.key_pressed(Key::U) {
            self.swap_panels();
        }
        if input.modifiers.ctrl && input.key_pressed(Key::T) {
            self.active_group_mut().new_tab();
        }
        if input.modifiers.ctrl && input.key_pressed(Key::W) {
            let idx = self.active_group_mut().active_tab;
            self.active_group_mut().close_tab(idx);
        }
        if input.modifiers.ctrl && input.key_pressed(Key::D) {
            self.dialog = DialogState::Favorites;
        }

        let num_keys = [
            (Key::Num1, 0usize), (Key::Num2, 1), (Key::Num3, 2),
            (Key::Num4, 3), (Key::Num5, 4), (Key::Num6, 5),
            (Key::Num7, 6), (Key::Num8, 7), (Key::Num9, 8),
        ];
        for (key, slot) in num_keys {
            if input.modifiers.ctrl && input.key_pressed(key) {
                if input.modifiers.shift {
                    let path = self.active_panel_mut().current_path.to_string_lossy().to_string();
                    self.config.quick_slots[slot] = Some(path.clone());
                    save_config(&self.config);
                    self.status_message = format!("Слот Ctrl+{} сохранён: {}", slot + 1, path);
                } else if let Some(p) = self.config.quick_slots[slot].clone() {
                    self.active_panel_mut().navigate_to(PathBuf::from(p));
                    self.active_group_mut().refresh_active_label();
                } else {
                    self.status_message = format!("Слот Ctrl+{} пуст. Используйте Ctrl+Shift+{} чтобы сохранить текущую папку", slot + 1, slot + 1);
                }
            }
        }

        if input.modifiers.ctrl && input.key_pressed(Key::M) {
            let paths = self.active_panel_mut().selected_paths();
            if !paths.is_empty() {
                self.dialog = DialogState::BatchRename {
                    paths,
                    rule: RenameRule {
                        find: String::new(),
                        replace_with: String::new(),
                        use_regex: false,
                        add_counter: false,
                        counter_start: 1,
                        counter_digits: 3,
                    },
                    preview: Vec::new(),
                };
            } else {
                self.status_message = "Выберите файлы для группового переименования".to_string();
            }
        }

        if input.modifiers.ctrl && input.modifiers.alt && input.key_pressed(Key::S) {
            self.run_compare_panels();
        }

        if input.modifiers.alt && input.key_pressed(Key::ArrowLeft) {
            self.active_panel_mut().go_back();
        }
        if input.modifiers.alt && input.key_pressed(Key::ArrowRight) {
            self.active_panel_mut().go_forward();
        }

        if input.key_pressed(Key::F3) {
            self.open_viewer();
        }
        if input.key_pressed(Key::F4) {
            self.open_editor();
        }
        if input.key_pressed(Key::F5) {
            self.do_copy_or_move(false);
        }
        if input.key_pressed(Key::F6) {
            if input.modifiers.shift {
                self.start_rename();
            } else {
                self.do_copy_or_move(true);
            }
        }
        if input.key_pressed(Key::F7) {
            self.dialog = DialogState::NewFolder { name: String::new() };
        }
        if input.key_pressed(Key::F8) {
            let paths = self.active_panel_mut().selected_paths();
            if !paths.is_empty() {
                let mode = if input.modifiers.shift { DeleteMode::Permanent } else { DeleteMode::ToTrash };
                self.dialog = DialogState::DeleteConfirm { paths, mode };
            }
        }
        if input.key_pressed(Key::Delete) {
            let paths = self.active_panel_mut().selected_paths();
            if !paths.is_empty() {
                let mode = if input.modifiers.shift { DeleteMode::Permanent } else { DeleteMode::ToTrash };
                self.dialog = DialogState::DeleteConfirm { paths, mode };
            }
        }
        if input.key_pressed(Key::F2) {
            self.start_rename();
        }
        if input.key_pressed(Key::F9) {
            self.dialog = DialogState::Settings {
                theme: self.config.theme,
                font: self.config.font_choice,
                columns: self.config.columns,
            };
        }
        if input.modifiers.alt && input.key_pressed(Key::F1) {
            self.dialog = DialogState::DriveSelect { which: ActivePanel::Left };
        }
        if input.modifiers.alt && input.key_pressed(Key::F2) {
            self.dialog = DialogState::DriveSelect { which: ActivePanel::Right };
        }
        if input.modifiers.ctrl && input.key_pressed(Key::R) {
            self.reload_both();
            self.status_message = "Панели обновлены".to_string();
        }
        if input.modifiers.ctrl && input.key_pressed(Key::H) {
            let new_val = !self.left.active().show_hidden;
            for tab in self.left.tabs.iter_mut().chain(self.right.tabs.iter_mut()) {
                tab.panel.show_hidden = new_val;
                tab.panel.reload();
            }
        }
        if input.modifiers.ctrl && input.key_pressed(Key::N) {
            self.dialog = DialogState::NewFile { name: String::new() };
        }
        if input.modifiers.ctrl && input.key_pressed(Key::G) {
            let current = self.active_panel_mut().current_path.to_string_lossy().to_string();
            self.dialog = DialogState::GoToPath { text: current };
        }
        if input.modifiers.alt && input.key_pressed(Key::F7) {
            self.dialog = DialogState::SearchDialog { query: String::new(), results: Vec::new(), searching: false };
        }
        if input.key_pressed(Key::F1) && !input.modifiers.alt {
            self.dialog = DialogState::About;
        }
        if input.key_pressed(Key::Space) {
            if let Some(path) = self.current_entry_path() {
                if path.is_dir() {
                    self.active_job = Some(spawn_dir_size_job(path));
                }
            }
        }

        let shift = input.modifiers.shift;
        if input.key_pressed(Key::ArrowDown) {
            let panel = self.active_panel_mut();
            if shift && !panel.entries.is_empty() {
                panel.selected.insert(panel.cursor);
            }
            if !panel.entries.is_empty() && panel.cursor + 1 < panel.entries.len() {
                panel.cursor += 1;
            }
        }
        if input.key_pressed(Key::ArrowUp) {
            let panel = self.active_panel_mut();
            if shift && !panel.entries.is_empty() {
                panel.selected.insert(panel.cursor);
            }
            if panel.cursor > 0 {
                panel.cursor -= 1;
            }
        }
        if input.key_pressed(Key::Home) {
            self.active_panel_mut().cursor = 0;
        }
        if input.key_pressed(Key::End) {
            let panel = self.active_panel_mut();
            if !panel.entries.is_empty() {
                panel.cursor = panel.entries.len() - 1;
            }
        }
        if input.key_pressed(Key::Insert) {
            let panel = self.active_panel_mut();
            if panel.entries.get(panel.cursor).map(|e| e.name != "..").unwrap_or(false) {
                if panel.selected.contains(&panel.cursor) {
                    panel.selected.remove(&panel.cursor);
                } else {
                    panel.selected.insert(panel.cursor);
                }
                if panel.cursor + 1 < panel.entries.len() {
                    panel.cursor += 1;
                }
            }
        }
        if input.key_pressed(Key::Enter) && !input.modifiers.ctrl {
            let idx = self.active_panel_mut().cursor;
            self.activate_entry(idx);
        }
        if input.key_pressed(Key::Backspace) {
            self.active_panel_mut().go_up();
        }
        if input.modifiers.ctrl && input.key_pressed(Key::Plus) {
            let panel = self.active_panel_mut();
            let count = panel.entries.len();
            for i in 0..count {
                if panel.entries[i].name != ".." {
                    panel.selected.insert(i);
                }
            }
        }
        if input.modifiers.ctrl && input.key_pressed(Key::Minus) {
            self.active_panel_mut().selected.clear();
        }
        if input.key_pressed(Key::Escape) {
            self.active_panel_mut().selected.clear();
        }
    }

    fn activate_entry(&mut self, idx: usize) {
        let is_dir;
        let path;
        {
            let panel = self.active_panel_mut();
            match panel.entries.get(idx) {
                Some(e) => {
                    is_dir = e.is_dir;
                    path = e.path.clone();
                }
                None => return,
            }
        }
        if is_dir {
            self.active_panel_mut().navigate_into(idx);
            self.active_group_mut().refresh_active_label();
        } else {
            match open::that(&path) {
                Ok(()) => {
                    self.status_message = format!("Открыто: {}", path.to_string_lossy());
                }
                Err(e) => {
                    self.status_message = format!("Не удалось открыть: {}", e);
                }
            }
        }
    }
}

impl eframe::App for FasdApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if let DialogState::FirstRun { theme, font, .. } = &self.dialog {
            apply_theme_and_font(ctx, *theme, *font, self.config.font_scale);
            self.show_first_run_screen(ctx);
            return;
        }

        self.apply_theme(ctx);
        self.poll_active_job(ctx);
        self.handle_global_keys(ctx);
        self.handle_zoom(ctx);

        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("FasdCommander").strong().size(18.0));
                ui.separator();
                if ui.button("F3 Просмотр").clicked() { self.open_viewer(); }
                if ui.button("F4 Правка").clicked() { self.open_editor(); }
                if ui.button("F5 Копир").clicked() { self.do_copy_or_move(false); }
                if ui.button("F6 Перенос").clicked() { self.do_copy_or_move(true); }
                if ui.button("F7 Папка").clicked() {
                    self.dialog = DialogState::NewFolder { name: String::new() };
                }
                if ui.button("F8 Удалить").clicked() {
                    let paths = self.active_panel_mut().selected_paths();
                    if !paths.is_empty() {
                        self.dialog = DialogState::DeleteConfirm { paths, mode: DeleteMode::ToTrash };
                    }
                }
                if ui.button("Ctrl+M Переим.группой").clicked() {
                    let paths = self.active_panel_mut().selected_paths();
                    if !paths.is_empty() {
                        self.dialog = DialogState::BatchRename {
                            paths,
                            rule: RenameRule {
                                find: String::new(),
                                replace_with: String::new(),
                                use_regex: false,
                                add_counter: false,
                                counter_start: 1,
                                counter_digits: 3,
                            },
                            preview: Vec::new(),
                        };
                    }
                }
                if ui.button("F9 Настройки").clicked() {
                    self.dialog = DialogState::Settings {
                        theme: self.config.theme,
                        font: self.config.font_choice,
                        columns: self.config.columns,
                    };
                }
                if ui.button("Ctrl+D Избранное").clicked() {
                    self.dialog = DialogState::Favorites;
                }
                if ui.button("Ctrl+Alt+S Сравнить").clicked() {
                    self.run_compare_panels();
                }
                if ui.button("F1 О программе").clicked() {
                    self.dialog = DialogState::About;
                }
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Командная строка:");
                let resp = ui.text_edit_singleline(&mut self.command_line);
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    self.run_command_line();
                }
                if ui.button("Выполнить").clicked() {
                    self.run_command_line();
                }
            });
            ui.horizontal(|ui| {
                ui.label(&self.status_message);
                ui.separator();
                ui.label(format!("Левая: {}", self.left.active().current_path.to_string_lossy()));
                ui.separator();
                ui.label(format!("Правая: {}", self.right.active().current_path.to_string_lossy()));
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(2, |columns| {
                let is_left_active = self.active == ActivePanel::Left;
                let drives = self.drives.clone();
                let theme = self.config.theme;
                let visible_columns = self.config.columns;
                {
                    let mut events = PanelEvents::default();
                    render_tabs_and_panel(
                        &mut columns[0],
                        "Левая панель",
                        &mut self.left,
                        is_left_active,
                        &drives,
                        theme,
                        &visible_columns,
                        &mut events,
                    );
                    apply_panel_events(self, ActivePanel::Left, events);
                }
                {
                    let mut events = PanelEvents::default();
                    render_tabs_and_panel(
                        &mut columns[1],
                        "Правая панель",
                        &mut self.right,
                        !is_left_active,
                        &drives,
                        theme,
                        &visible_columns,
                        &mut events,
                    );
                    apply_panel_events(self, ActivePanel::Right, events);
                }
            });
        });

        self.show_dialogs(ctx);
    }
}

#[derive(Default)]
struct PanelEvents {
    activate: bool,
    nav_idx: Option<usize>,
    up_clicked: bool,
    back_clicked: bool,
    forward_clicked: bool,
    drive_clicked: Option<String>,
    copy_to_path: Option<(PathBuf, bool)>,
    rename_path: Option<PathBuf>,
    delete_path: Option<PathBuf>,
    properties_path: Option<PathBuf>,
    new_tab: bool,
    switch_tab: Option<usize>,
    close_tab: Option<usize>,
    checksum_path: Option<PathBuf>,
    open_terminal_path: Option<PathBuf>,
}

fn apply_panel_events(app: &mut FasdApp, which: ActivePanel, events: PanelEvents) {
    if events.activate {
        app.active = which;
    }
    if events.new_tab {
        app.active = which;
        app.active_group_mut().new_tab();
    }
    if let Some(idx) = events.switch_tab {
        app.active = which;
        app.active_group_mut().active_tab = idx;
    }
    if let Some(idx) = events.close_tab {
        app.active = which;
        app.active_group_mut().close_tab(idx);
    }
    if let Some(idx) = events.nav_idx {
        app.active = which;
        app.activate_entry(idx);
    }
    if events.up_clicked {
        app.active = which;
        app.active_panel_mut().go_up();
    }
    if events.back_clicked {
        app.active = which;
        app.active_panel_mut().go_back();
    }
    if events.forward_clicked {
        app.active = which;
        app.active_panel_mut().go_forward();
    }
    if let Some(drv) = events.drive_clicked {
        app.active = which;
        app.active_panel_mut().navigate_to(PathBuf::from(drv));
        app.active_group_mut().refresh_active_label();
    }
    if let Some((p, _is_dir)) = events.copy_to_path {
        app.active = which;
        let dest = app.inactive_group_mut().active().current_path.to_string_lossy().to_string();
        app.dialog = DialogState::CopyConfirm { sources: vec![p], dest, is_move: false };
    }
    if let Some(p) = events.rename_path {
        app.active = which;
        let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        app.dialog = DialogState::Rename { old_path: p, new_name: name };
    }
    if let Some(p) = events.delete_path {
        app.active = which;
        app.dialog = DialogState::DeleteConfirm { paths: vec![p], mode: DeleteMode::ToTrash };
    }
    if let Some(p) = events.properties_path {
        app.active = which;
        app.open_properties();
        let _ = p;
    }
    if let Some(p) = events.checksum_path {
        app.active = which;
        app.dialog = DialogState::Checksum { path: p, result: None, algo: ChecksumAlgo::Sha256 };
    }
    if let Some(p) = events.open_terminal_path {
        app.active = which;
        app.open_terminal_at(&p);
    }
}

impl FasdApp {
    fn show_first_run_screen(&mut self, ctx: &Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(20.0);
                let (rect, _resp) = ui.allocate_exact_size(Vec2::new(72.0, 72.0), egui::Sense::hover());
                paint_logo_bolt(ui.painter(), rect);
                ui.add_space(10.0);
                ui.heading("Добро пожаловать в FasdCommander");
                ui.add_space(6.0);
                ui.label("Универсальный двухпанельный файловый менеджер");
                ui.add_space(24.0);
            });

            let (mut theme, mut font, mut left, mut right) = match &self.dialog {
                DialogState::FirstRun { theme, font, left, right } => (*theme, *font, left.clone(), right.clone()),
                _ => return,
            };

            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Выберите тему оформления").strong());
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.add_space((ui.available_width() / 2.0 - 280.0).max(0.0));
                    for t in [AppTheme::Light, AppTheme::Dark, AppTheme::TotalClassic, AppTheme::ScreenshotBlue, AppTheme::Norton] {
                        if ui.selectable_label(theme == t, t.label()).clicked() {
                            theme = t;
                        }
                    }
                });
                ui.add_space(6.0);
                ui.label(RichText::new("Тему всегда можно изменить позже в меню настроек (F9)").small().italics());
                ui.add_space(20.0);

                ui.label(RichText::new("Выберите шрифт интерфейса").strong());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.add_space((ui.available_width() / 2.0 - 280.0).max(0.0));
                    for choice in [FontChoice::Proportional, FontChoice::Monospace, FontChoice::Compact, FontChoice::Large] {
                        if ui.selectable_label(font == choice, choice.label()).clicked() {
                            font = choice;
                        }
                    }
                });
                ui.add_space(24.0);

                ui.label(RichText::new("Стартовые пути панелей").strong());
                ui.add_space(8.0);
            });

            ui.columns(2, |columns| {
                columns[0].vertical_centered(|ui| {
                    ui.label("Левая панель:");
                    ui.text_edit_singleline(&mut left);
                    ui.horizontal(|ui| {
                        for drv in list_drives() {
                            if ui.small_button(&drv).clicked() {
                                left = drv;
                            }
                        }
                    });
                    if ui.button("Указать свой путь...").clicked() {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            left = folder.to_string_lossy().to_string();
                        }
                    }
                });
                columns[1].vertical_centered(|ui| {
                    ui.label("Правая панель:");
                    ui.text_edit_singleline(&mut right);
                    ui.horizontal(|ui| {
                        for drv in list_drives() {
                            if ui.small_button(&drv).clicked() {
                                right = drv;
                            }
                        }
                    });
                    if ui.button("Указать свой путь...").clicked() {
                        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                            right = folder.to_string_lossy().to_string();
                        }
                    }
                });
            });

            self.dialog = DialogState::FirstRun {
                theme,
                font,
                left: left.clone(),
                right: right.clone(),
            };

            ui.add_space(30.0);
            ui.vertical_centered(|ui| {
                ui.label(RichText::new("Совет: Ctrl + колесо мыши меняет размер шрифта в любой момент").small());
                ui.add_space(10.0);
                if ui.add_sized(Vec2::new(220.0, 38.0), egui::Button::new(RichText::new("Начать работу").size(16.0))).clicked() {
                    self.config.theme = theme;
                    self.config.font_choice = font;
                    self.config.left_path = left.clone();
                    self.config.right_path = right.clone();
                    self.config.first_run_done = true;
                    save_config(&self.config);
                    let lp = PathBuf::from(&left);
                    let rp = PathBuf::from(&right);
                    self.left = PanelGroup::new(if lp.exists() { lp } else { PathBuf::from(default_left_path()) });
                    self.right = PanelGroup::new(if rp.exists() { rp } else { PathBuf::from(default_right_path()) });
                    self.dialog = DialogState::None;
                }
            });
        });
    }
}

fn paint_logo_bolt(painter: &egui::Painter, rect: egui::Rect) {
    let bg = egui::Shape::rect_filled(rect, Rounding::same(14.0), Color32::from_rgb(11, 15, 23));
    painter.add(bg);
    let w = rect.width();
    let h = rect.height();
    let left_rect = egui::Rect::from_min_size(rect.left_top(), Vec2::new(w * 0.48, h));
    let right_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left() + w * 0.52, rect.top()),
        rect.right_bottom(),
    );
    painter.rect_filled(left_rect, Rounding::ZERO, Color32::from_rgb(217, 80, 26));
    painter.rect_filled(right_rect, Rounding::ZERO, Color32::from_rgb(26, 120, 217));

    let p = |xf: f32, yf: f32| egui::pos2(rect.left() + w * xf, rect.top() + h * yf);
    let bolt = vec![
        p(0.58, 0.12),
        p(0.40, 0.50),
        p(0.50, 0.50),
        p(0.42, 0.88),
        p(0.66, 0.46),
        p(0.55, 0.46),
        p(0.66, 0.12),
    ];
    painter.add(egui::Shape::convex_polygon(
        bolt,
        Color32::from_rgb(255, 240, 220),
        Stroke::new(1.5, Color32::from_rgb(11, 15, 23)),
    ));
    painter.rect_stroke(rect, Rounding::same(14.0), Stroke::new(2.0, Color32::from_rgb(42, 49, 66)));
}

fn render_tabs_and_panel(
    ui: &mut Ui,
    title: &str,
    group: &mut PanelGroup,
    is_active: bool,
    drives: &[String],
    theme: AppTheme,
    visible_columns: &VisibleColumns,
    events: &mut PanelEvents,
) {
    let frame_stroke = if is_active {
        Stroke::new(2.0, Color32::from_rgb(255, 140, 60))
    } else {
        Stroke::new(1.0, Color32::GRAY)
    };

    egui::Frame::none()
        .stroke(frame_stroke)
        .rounding(Rounding::same(4.0))
        .inner_margin(egui::Margin::same(4.0))
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height());

            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong());
                if ui.small_button("Назад").clicked() {
                    events.activate = true;
                    events.back_clicked = true;
                }
                if ui.small_button("Вперёд").clicked() {
                    events.activate = true;
                    events.forward_clicked = true;
                }
                if ui.small_button("Вверх").clicked() {
                    events.activate = true;
                    events.up_clicked = true;
                }
                if ui.small_button("+ вкладка").clicked() {
                    events.activate = true;
                    events.new_tab = true;
                }
            });

            ui.horizontal_wrapped(|ui| {
                for (idx, tab) in group.tabs.iter().enumerate() {
                    let selected = idx == group.active_tab;
                    let resp = ui.selectable_label(selected, &tab.label);
                    if resp.clicked() {
                        events.activate = true;
                        events.switch_tab = Some(idx);
                    }
                    if group.tabs.len() > 1 && ui.small_button("x").clicked() {
                        events.activate = true;
                        events.close_tab = Some(idx);
                    }
                }
            });

            ui.horizontal_wrapped(|ui| {
                for drv in drives {
                    if ui.small_button(drv).clicked() {
                        events.activate = true;
                        events.drive_clicked = Some(drv.clone());
                    }
                }
            });

            let panel = group.active_mut();
            ui.horizontal(|ui| {
                ui.label(RichText::new(panel.current_path.to_string_lossy().to_string()).italics());
                if !panel.quick_search.is_empty() {
                    ui.label(RichText::new(format!("  Поиск: {}", panel.quick_search)).color(Color32::from_rgb(255, 200, 80)));
                }
            });
            if ui.checkbox(&mut panel.show_hidden, "Показывать скрытые файлы").changed() {
                panel.reload();
            }
            ui.separator();

            render_file_list(ui, title, panel, is_active, visible_columns, theme, events);
        });
}

fn theme_palette(theme: AppTheme) -> ThemePalette {
    match theme {
        AppTheme::Light => ThemePalette {
            dir_color: Color32::from_rgb(20, 70, 160),
            readonly_color: Color32::from_rgb(170, 40, 40),
            diff_color: Color32::from_rgb(190, 70, 30),
            cursor_bg: Color32::from_rgb(150, 190, 245),
            selected_bg: Color32::from_rgb(255, 230, 160),
            diff_bg: Color32::from_rgb(255, 210, 180),
        },
        AppTheme::Dark => ThemePalette {
            dir_color: Color32::from_rgb(120, 180, 255),
            readonly_color: Color32::from_rgb(220, 100, 100),
            diff_color: Color32::from_rgb(255, 120, 90),
            cursor_bg: Color32::from_rgb(60, 90, 140),
            selected_bg: Color32::from_rgb(80, 60, 30),
            diff_bg: Color32::from_rgb(60, 30, 20),
        },
        AppTheme::TotalClassic => ThemePalette {
            dir_color: Color32::from_rgb(255, 255, 255),
            readonly_color: Color32::from_rgb(255, 120, 120),
            diff_color: Color32::from_rgb(255, 200, 0),
            cursor_bg: Color32::from_rgb(80, 230, 230),
            selected_bg: Color32::from_rgb(0, 0, 100),
            diff_bg: Color32::from_rgb(0, 60, 60),
        },
        AppTheme::ScreenshotBlue => ThemePalette {
            dir_color: Color32::from_rgb(30, 30, 150),
            readonly_color: Color32::from_rgb(170, 40, 40),
            diff_color: Color32::from_rgb(190, 90, 20),
            cursor_bg: Color32::from_rgb(150, 190, 245),
            selected_bg: Color32::from_rgb(220, 220, 160),
            diff_bg: Color32::from_rgb(255, 220, 190),
        },
        AppTheme::Norton => ThemePalette {
            dir_color: Color32::from_rgb(255, 255, 100),
            readonly_color: Color32::from_rgb(255, 100, 100),
            diff_color: Color32::from_rgb(255, 150, 0),
            cursor_bg: Color32::from_rgb(0, 200, 200),
            selected_bg: Color32::from_rgb(60, 60, 60),
            diff_bg: Color32::from_rgb(50, 30, 0),
        },
    }
}

struct ThemePalette {
    dir_color: Color32,
    readonly_color: Color32,
    diff_color: Color32,
    cursor_bg: Color32,
    selected_bg: Color32,
    diff_bg: Color32,
}

fn render_file_list(
    ui: &mut Ui,
    title: &str,
    panel: &mut PanelState,
    is_active: bool,
    visible_columns: &VisibleColumns,
    theme: AppTheme,
    events: &mut PanelEvents,
) {
    ui.push_id(title, |ui| {
        render_file_table(ui, panel, is_active, visible_columns, theme, events);
    });
}

fn render_file_table(
    ui: &mut Ui,
    panel: &mut PanelState,
    is_active: bool,
    visible_columns: &VisibleColumns,
    theme: AppTheme,
    events: &mut PanelEvents,
) {
    use egui_extras::{TableBuilder, Column};

    let palette = theme_palette(theme);
    let row_height = ui.text_style_height(&egui::TextStyle::Body) + 6.0;
    let count = panel.entries.len();
    let mut sort_clicked: Option<SortKey> = None;

    let mut builder = TableBuilder::new(ui)
        .striped(false)
        .resizable(true)
        .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
        .column(Column::auto().at_least(22.0).clip(true))
        .column(Column::remainder().at_least(80.0).clip(true));

    if visible_columns.ext {
        builder = builder.column(Column::initial(46.0).at_least(30.0).clip(true));
    }
    if visible_columns.size {
        builder = builder.column(Column::initial(78.0).at_least(50.0).clip(true));
    }
    if visible_columns.date {
        builder = builder.column(Column::initial(120.0).at_least(80.0).clip(true));
    }
    if visible_columns.attr {
        builder = builder.column(Column::initial(50.0).at_least(36.0).clip(true));
    }

    builder
        .header(row_height + 2.0, |mut header| {
            header.col(|ui| { ui.label(""); });
            header.col(|ui| {
                if ui.button(RichText::new("Имя").strong()).clicked() {
                    sort_clicked = Some(SortKey::Name);
                }
            });
            if visible_columns.ext {
                header.col(|ui| {
                    if ui.button(RichText::new("Расш").strong()).clicked() {
                        sort_clicked = Some(SortKey::Ext);
                    }
                });
            }
            if visible_columns.size {
                header.col(|ui| {
                    if ui.button(RichText::new("Размер").strong()).clicked() {
                        sort_clicked = Some(SortKey::Size);
                    }
                });
            }
            if visible_columns.date {
                header.col(|ui| {
                    if ui.button(RichText::new("Дата").strong()).clicked() {
                        sort_clicked = Some(SortKey::Modified);
                    }
                });
            }
            if visible_columns.attr {
                header.col(|ui| { ui.strong("Атр"); });
            }
        })
        .body(|body| {
            body.rows(row_height, count, |mut row| {
                let idx = row.index();
                let entry = panel.entries[idx].clone();
                let is_selected = panel.selected.contains(&idx);
                let is_cursor = panel.cursor == idx;
                let is_diff = panel.compare_diff.contains(&entry.name);

                row.set_selected(is_cursor && is_active);

                let mut text_color = if entry.is_dir {
                    Some(palette.dir_color)
                } else {
                    None
                };
                if entry.readonly {
                    text_color = Some(palette.readonly_color);
                }
                if is_diff {
                    text_color = Some(palette.diff_color);
                }

                let bg = if is_cursor && is_active {
                    Some(palette.cursor_bg)
                } else if is_selected {
                    Some(palette.selected_bg)
                } else if is_diff {
                    Some(palette.diff_bg)
                } else {
                    None
                };

                let display_name = if entry.is_dir { format!("[{}]", entry.name) } else { entry.name.clone() };
                let ext_text = if entry.is_dir { String::new() } else { ext_of(&entry.name) };
                let size_text = format_size(entry.size, entry.is_dir, entry.dir_size_computed);
                let date_text = format_modified(entry.modified);
                let attr_text = if entry.readonly { "r-" } else { "rw" }.to_string();

                row.col(|ui| {
                    if let Some(c) = bg {
                        ui.painter().rect_filled(ui.max_rect(), Rounding::ZERO, c);
                    }
                    let (icon_rect, _) = ui.allocate_exact_size(Vec2::new(15.0, 15.0), egui::Sense::hover());
                    paint_file_icon(ui.painter(), icon_rect, &entry);
                });

                let mut clicked = false;
                let mut double_clicked = false;

                row.col(|ui| {
                    if let Some(c) = bg {
                        ui.painter().rect_filled(ui.max_rect(), Rounding::ZERO, c);
                    }
                    let mut rt = RichText::new(&display_name);
                    if let Some(c) = text_color { rt = rt.color(c); }
                    if entry.is_symlink { rt = rt.italics(); }
                    let resp = ui.add(egui::Label::new(rt).sense(egui::Sense::click()).selectable(false));
                    if resp.clicked() { clicked = true; }
                    if resp.double_clicked() { double_clicked = true; }
                    attach_context_menu(&resp, ui, panel, idx, &entry, events);
                });

                if visible_columns.ext {
                    row.col(|ui| {
                        if let Some(c) = bg {
                            ui.painter().rect_filled(ui.max_rect(), Rounding::ZERO, c);
                        }
                        let mut rt = RichText::new(&ext_text);
                        if let Some(c) = text_color { rt = rt.color(c); }
                        ui.label(rt);
                    });
                }
                if visible_columns.size {
                    row.col(|ui| {
                        if let Some(c) = bg {
                            ui.painter().rect_filled(ui.max_rect(), Rounding::ZERO, c);
                        }
                        let mut rt = RichText::new(&size_text);
                        if let Some(c) = text_color { rt = rt.color(c); }
                        ui.label(rt);
                    });
                }
                if visible_columns.date {
                    row.col(|ui| {
                        if let Some(c) = bg {
                            ui.painter().rect_filled(ui.max_rect(), Rounding::ZERO, c);
                        }
                        let mut rt = RichText::new(&date_text);
                        if let Some(c) = text_color { rt = rt.color(c); }
                        ui.label(rt);
                    });
                }
                if visible_columns.attr {
                    row.col(|ui| {
                        if let Some(c) = bg {
                            ui.painter().rect_filled(ui.max_rect(), Rounding::ZERO, c);
                        }
                        let mut rt = RichText::new(&attr_text);
                        if let Some(c) = text_color { rt = rt.color(c); }
                        ui.label(rt);
                    });
                }

                if clicked {
                    events.activate = true;
                    panel.cursor = idx;
                }
                if double_clicked {
                    events.activate = true;
                    events.nav_idx = Some(idx);
                }
            });
        });

    if let Some(key) = sort_clicked {
        if panel.sort_key == key {
            panel.sort_desc = !panel.sort_desc;
        }
        panel.sort_key = key;
        panel.apply_sort();
    }
}

fn attach_context_menu(
    resp: &egui::Response,
    _ui: &mut Ui,
    panel: &mut PanelState,
    idx: usize,
    entry: &FileEntry,
    events: &mut PanelEvents,
) {
    let path = entry.path.clone();
    let is_dir = entry.is_dir;
    resp.context_menu(|ui| {
        events.activate = true;
        panel.cursor = idx;

        if ui.button("Открыть").clicked() {
            events.nav_idx = Some(idx);
            ui.close_menu();
        }
        if ui.button("Копировать в...").clicked() {
            events.copy_to_path = Some((path.clone(), is_dir));
            ui.close_menu();
        }
        if ui.button("Переименовать").clicked() {
            events.rename_path = Some(path.clone());
            ui.close_menu();
        }
        if ui.button("Удалить").clicked() {
            events.delete_path = Some(path.clone());
            ui.close_menu();
        }
        ui.separator();
        if is_dir && ui.button("Подсчитать размер папки").clicked() {
            events.properties_path = Some(path.clone());
            ui.close_menu();
        }
        #[cfg(unix)]
        {
            if ui.button("Сделать исполняемым (chmod +x)").clicked() {
                let _ = make_executable(&path);
                ui.close_menu();
            }
        }
        #[cfg(windows)]
        {
            if ui.button("Снять атрибут \"только чтение\"").clicked() {
                let _ = make_executable(&path);
                ui.close_menu();
            }
        }
        if ui.button("Переключить атрибут \"только чтение\"").clicked() {
            let _ = toggle_readonly(&path);
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Контрольная сумма (SHA-256)").clicked() {
            events.checksum_path = Some(path.clone());
            ui.close_menu();
        }
        if ui.button("Открыть терминал здесь").clicked() {
            events.open_terminal_path = Some(path.clone());
            ui.close_menu();
        }
        ui.separator();
        if ui.button("Свойства").clicked() {
            events.properties_path = Some(path.clone());
            ui.close_menu();
        }
    });
}

fn paint_file_icon(painter: &egui::Painter, rect: egui::Rect, entry: &FileEntry) {
    if entry.name == ".." {
        painter.rect_filled(rect, Rounding::same(2.0), Color32::from_rgb(160, 160, 160));
        return;
    }
    if entry.is_dir {
        let color = Color32::from_rgb(255, 196, 84);
        painter.rect_filled(rect, Rounding::same(2.0), color);
        let tab_rect = egui::Rect::from_min_size(rect.left_top(), Vec2::new(rect.width() * 0.5, rect.height() * 0.3));
        painter.rect_filled(tab_rect, Rounding::same(1.0), color);
        return;
    }

    let ext = ext_of(&entry.name);
    let (color, label): (Color32, &str) = match ext.as_str() {
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" | "svg" | "tiff" => (Color32::from_rgb(120, 200, 130), "I"),
        "mp4" | "mkv" | "avi" | "mov" | "webm" | "flv" => (Color32::from_rgb(200, 110, 220), "V"),
        "mp3" | "wav" | "flac" | "ogg" | "aac" | "m4a" => (Color32::from_rgb(110, 180, 220), "A"),
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" => (Color32::from_rgb(220, 170, 90), "Z"),
        "txt" | "md" | "log" | "csv" | "json" | "xml" | "yaml" | "yml" | "toml" | "ini" => (Color32::from_rgb(200, 200, 200), "T"),
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "java" | "go" | "rb" | "php" | "sh" | "html" | "css" => (Color32::from_rgb(120, 170, 255), "C"),
        "pdf" => (Color32::from_rgb(220, 90, 90), "P"),
        "doc" | "docx" | "odt" => (Color32::from_rgb(70, 110, 220), "D"),
        "xls" | "xlsx" | "ods" => (Color32::from_rgb(70, 160, 100), "X"),
        "exe" | "msi" | "bat" => (Color32::from_rgb(180, 180, 90), "E"),
        _ => (Color32::from_rgb(150, 150, 150), "F"),
    };
    painter.rect_filled(rect, Rounding::same(2.0), color);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::monospace(9.0),
        Color32::from_rgb(20, 20, 20),
    );
}

fn truncate_name(name: &str, max_len: usize) -> String {
    if name.chars().count() <= max_len {
        name.to_string()
    } else {
        let truncated: String = name.chars().take(max_len.saturating_sub(3)).collect();
        format!("{}...", truncated)
    }
}

impl FasdApp {
    fn show_dialogs(&mut self, ctx: &Context) {
        let dialog_snapshot = self.dialog.clone();
        match dialog_snapshot {
            DialogState::None => {}
            DialogState::FirstRun { .. } => {}
            DialogState::NewFolder { mut name } => {
                let mut open = true;
                let mut create = false;
                egui::Window::new("Новая папка (F7)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label("Имя новой папки:");
                        let resp = ui.text_edit_singleline(&mut name);
                        resp.request_focus();
                        if ui.input(|i| i.key_pressed(Key::Enter)) {
                            create = true;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Создать").clicked() {
                                create = true;
                            }
                            if ui.button("Отмена").clicked() {
                                open = false;
                            }
                        });
                    });
                if create && !name.trim().is_empty() {
                    let target = self.active_panel_mut().current_path.join(name.trim());
                    match fs::create_dir_all(&target) {
                        Ok(()) => {
                            self.status_message = format!("Папка создана: {}", target.to_string_lossy());
                            self.active_panel_mut().reload();
                            self.dialog = DialogState::None;
                        }
                        Err(e) => {
                            self.dialog = DialogState::ErrorMsg { message: format!("Ошибка создания папки: {}", e) };
                        }
                    }
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::NewFolder { name };
                }
            }
            DialogState::NewFile { mut name } => {
                let mut open = true;
                let mut create = false;
                egui::Window::new("Новый файл (Ctrl+N)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label("Имя нового файла:");
                        let resp = ui.text_edit_singleline(&mut name);
                        resp.request_focus();
                        if ui.input(|i| i.key_pressed(Key::Enter)) {
                            create = true;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Создать").clicked() {
                                create = true;
                            }
                            if ui.button("Отмена").clicked() {
                                open = false;
                            }
                        });
                    });
                if create && !name.trim().is_empty() {
                    let target = self.active_panel_mut().current_path.join(name.trim());
                    match fs::File::create(&target) {
                        Ok(_) => {
                            self.status_message = format!("Файл создан: {}", target.to_string_lossy());
                            self.active_panel_mut().reload();
                            self.dialog = DialogState::None;
                        }
                        Err(e) => {
                            self.dialog = DialogState::ErrorMsg { message: format!("Ошибка создания файла: {}", e) };
                        }
                    }
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::NewFile { name };
                }
            }
            DialogState::Rename { old_path, mut new_name } => {
                let mut open = true;
                let mut confirm = false;
                egui::Window::new("Переименовать (F2 / Shift+F6)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(format!("Старое имя: {}", old_path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
                        let resp = ui.text_edit_singleline(&mut new_name);
                        resp.request_focus();
                        if ui.input(|i| i.key_pressed(Key::Enter)) {
                            confirm = true;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Переименовать").clicked() {
                                confirm = true;
                            }
                            if ui.button("Отмена").clicked() {
                                open = false;
                            }
                        });
                    });
                if confirm && !new_name.trim().is_empty() {
                    if let Some(parent) = old_path.parent() {
                        let new_path = parent.join(new_name.trim());
                        match fs::rename(&old_path, &new_path) {
                            Ok(()) => {
                                self.status_message = "Переименовано".to_string();
                                self.reload_both();
                                self.dialog = DialogState::None;
                            }
                            Err(e) => {
                                self.dialog = DialogState::ErrorMsg { message: format!("Ошибка переименования: {}", e) };
                            }
                        }
                    }
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::Rename { old_path, new_name };
                }
            }
            DialogState::DeleteConfirm { paths, mode } => {
                let mut do_delete = false;
                let mut cancel = false;
                let mut chosen_mode = mode;
                egui::Window::new("Подтверждение удаления (F8 в корзину / Shift+F8 безвозвратно)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(format!("Удалить {} объект(ов)?", paths.len()));
                        for p in paths.iter().take(8) {
                            ui.label(format!("  {}", p.to_string_lossy()));
                        }
                        if paths.len() > 8 {
                            ui.label("  ...");
                        }
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut chosen_mode, DeleteMode::ToTrash, "В корзину");
                            ui.radio_value(&mut chosen_mode, DeleteMode::Permanent, "Безвозвратно");
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Удалить").clicked() {
                                do_delete = true;
                            }
                            if ui.button("Отмена").clicked() {
                                cancel = true;
                            }
                        });
                    });
                if do_delete {
                    self.active_job = Some(spawn_delete_job(paths, chosen_mode));
                    self.dialog = DialogState::Progress { message: "Удаление...".to_string(), current: 0, total: 0 };
                } else if cancel {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::DeleteConfirm { paths, mode: chosen_mode };
                }
            }
            DialogState::CopyConfirm { sources, mut dest, is_move } => {
                let mut do_op = false;
                let mut cancel = false;
                let verb = if is_move { "Перемещение" } else { "Копирование" };
                egui::Window::new(format!("{} (F5/F6)", verb))
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(format!("{} {} объект(ов) в:", verb, sources.len()));
                        ui.text_edit_singleline(&mut dest);
                        ui.horizontal(|ui| {
                            if ui.button(verb).clicked() {
                                do_op = true;
                            }
                            if ui.button("Отмена").clicked() {
                                cancel = true;
                            }
                        });
                    });
                if do_op {
                    let dest_path = PathBuf::from(dest.clone());
                    self.active_job = Some(spawn_copy_job(sources, dest_path, is_move));
                    self.dialog = DialogState::Progress { message: format!("{}...", verb), current: 0, total: 0 };
                } else if cancel {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::CopyConfirm { sources, dest, is_move };
                }
            }
            DialogState::ConflictDialog { src, dst } => {
                let mut choice: Option<ConflictChoice> = None;
                egui::Window::new("Файл уже существует")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(format!("Источник: {}", src.to_string_lossy()));
                        ui.label(format!("Назначение уже существует: {}", dst.to_string_lossy()));
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("Заменить").clicked() {
                                choice = Some(ConflictChoice::Replace);
                            }
                            if ui.button("Заменить все").clicked() {
                                choice = Some(ConflictChoice::ReplaceAll);
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.button("Пропустить").clicked() {
                                choice = Some(ConflictChoice::Skip);
                            }
                            if ui.button("Пропустить все").clicked() {
                                choice = Some(ConflictChoice::SkipAll);
                            }
                            if ui.button("Переименовать").clicked() {
                                choice = Some(ConflictChoice::Rename);
                            }
                        });
                    });
                if let Some(c) = choice {
                    self.resolve_conflict(c);
                } else {
                    self.dialog = DialogState::ConflictDialog { src, dst };
                }
            }
            DialogState::Progress { message, current, total } => {
                let mut cancel = false;
                egui::Window::new("Выполнение операции")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(&message);
                        if total > 0 {
                            let frac = current as f32 / total as f32;
                            ui.add(egui::ProgressBar::new(frac).show_percentage());
                            ui.label(format!("{} из {}", current, total));
                        } else {
                            ui.spinner();
                        }
                        if ui.button("Отменить").clicked() {
                            cancel = true;
                        }
                    });
                if cancel {
                    self.cancel_active_job();
                } else {
                    self.dialog = DialogState::Progress { message, current, total };
                }
                ctx.request_repaint();
            }
            DialogState::Viewer { path, kind } => {
                let mut open = true;
                let path_for_uri = path.clone();
                egui::Window::new(format!("Просмотр (F3): {}", path.to_string_lossy()))
                    .collapsible(false)
                    .default_size(Vec2::new(800.0, 600.0))
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Закрыть").clicked() {
                                open = false;
                            }
                            if let Ok(meta) = fs::metadata(&path) {
                                ui.label(format!("Размер: {}", format_size(meta.len(), false, false)));
                            }
                        });
                        ui.separator();
                        match &kind {
                            ViewerKind::Text(content) => {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    ui.add(egui::TextEdit::multiline(&mut content.clone())
                                        .desired_width(f32::INFINITY)
                                        .interactive(false)
                                        .font(egui::TextStyle::Monospace));
                                });
                            }
                            ViewerKind::Image => {
                                egui::ScrollArea::both().show(ui, |ui| {
                                    let uri = format!("file://{}", path_for_uri.to_string_lossy());
                                    ui.add(
                                        egui::Image::new(uri)
                                            .max_width(ui.available_width())
                                            .shrink_to_fit()
                                    );
                                });
                            }
                            ViewerKind::Hex(lines) => {
                                egui::ScrollArea::vertical().show(ui, |ui| {
                                    for line in lines {
                                        ui.label(RichText::new(line).monospace().size(12.0));
                                    }
                                });
                            }
                            ViewerKind::Unsupported => {
                                ui.label("Не удалось открыть файл для просмотра.");
                            }
                        }
                    });
                if !open || ctx.input(|i| i.key_pressed(Key::Escape)) {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::Viewer { path, kind };
                }
            }
            DialogState::Editor { path, mut content, mut dirty } => {
                let mut open = true;
                let mut save = false;
                egui::Window::new(format!("Редактор (F4): {}", path.to_string_lossy()))
                    .collapsible(false)
                    .default_size(Vec2::new(700.0, 500.0))
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            if ui.button("Сохранить (Ctrl+S)").clicked() {
                                save = true;
                            }
                            if ui.button("Закрыть").clicked() {
                                open = false;
                            }
                            if dirty {
                                ui.label(RichText::new("изменено").color(Color32::YELLOW));
                            }
                        });
                        ui.separator();
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            let resp = ui.add(egui::TextEdit::multiline(&mut content)
                                .desired_width(f32::INFINITY)
                                .font(egui::TextStyle::Monospace));
                            if resp.changed() {
                                dirty = true;
                            }
                        });
                    });
                if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::S)) {
                    save = true;
                }
                if save {
                    match fs::write(&path, &content) {
                        Ok(()) => {
                            self.status_message = format!("Сохранено: {}", path.to_string_lossy());
                            dirty = false;
                            self.reload_both();
                        }
                        Err(e) => {
                            self.dialog = DialogState::ErrorMsg { message: format!("Ошибка сохранения: {}", e) };
                            return;
                        }
                    }
                }
                if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::Editor { path, content, dirty };
                }
            }
            DialogState::ErrorMsg { message } => {
                let mut open = true;
                egui::Window::new("Ошибка")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.colored_label(Color32::from_rgb(220, 80, 80), &message);
                        if ui.button("OK").clicked() {
                            open = false;
                        }
                    });
                if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::ErrorMsg { message };
                }
            }
            DialogState::About => {
                let mut open = true;
                egui::Window::new("О программе FasdCommander (F1)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(RichText::new("FasdCommander 2.2").strong().size(16.0));
                        ui.label("Универсальный двухпанельный файловый менеджер");
                        ui.label("Кроссплатформенный: Linux, Windows, macOS");
                        ui.add_space(8.0);
                        ui.label("Горячие клавиши (как в Total Commander):");
                        ui.label("F3 Просмотр  F4 Правка  F5 Копировать  F6 Перенос");
                        ui.label("F7 Новая папка  F8 Удалить (в корзину)  Shift+F8 безвозвратно");
                        ui.label("F2 Переименовать  Shift+F6 Переименовать");
                        ui.label("Tab Переключить панель  Ctrl+U Поменять панели местами");
                        ui.label("Alt+F1 / Alt+F2 Смена диска левой/правой панели");
                        ui.label("Ctrl+R Обновить  Ctrl+H Скрытые файлы  Insert Выделение");
                        ui.label("Ctrl+T Новая вкладка  Ctrl+W Закрыть вкладку");
                        ui.label("Ctrl+D Избранное  Ctrl+M Групповое переименование");
                        ui.label("Alt+Влево / Alt+Вправо История переходов  Space Размер папки");
                        ui.label("Alt+F7 Поиск файлов  Ctrl+G Перейти к пути");
                        ui.label("F9 Настройки (тема, шрифт, колонки)  Ctrl+колесо мыши Масштаб шрифта");
                        ui.label("Ctrl+Alt+S Сравнить папки  Ctrl+1..9 Быстрые закладки");
                        ui.add_space(8.0);
                        if ui.button("Закрыть").clicked() {
                            open = false;
                        }
                    });
                if !open {
                    self.dialog = DialogState::None;
                }
            }
            DialogState::GoToPath { mut text } => {
                let mut open = true;
                let mut go = false;
                egui::Window::new("Перейти к пути (Ctrl+G)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        let resp = ui.text_edit_singleline(&mut text);
                        resp.request_focus();
                        if ui.input(|i| i.key_pressed(Key::Enter)) {
                            go = true;
                        }
                        ui.horizontal(|ui| {
                            if ui.button("Перейти").clicked() {
                                go = true;
                            }
                            if ui.button("Отмена").clicked() {
                                open = false;
                            }
                        });
                    });
                if go {
                    let p = PathBuf::from(text.trim());
                    if p.exists() && p.is_dir() {
                        self.active_panel_mut().navigate_to(p);
                        self.active_group_mut().refresh_active_label();
                        self.dialog = DialogState::None;
                    } else {
                        self.dialog = DialogState::ErrorMsg { message: "Указанный путь не существует".to_string() };
                    }
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::GoToPath { text };
                }
            }
            DialogState::SearchDialog { mut query, results, searching } => {
                let mut open = true;
                let mut do_search = false;
                let mut go_to: Option<PathBuf> = None;
                egui::Window::new("Поиск файлов (Alt+F7)")
                    .collapsible(false)
                    .default_size(Vec2::new(600.0, 400.0))
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            let resp = ui.text_edit_singleline(&mut query);
                            resp.request_focus();
                            if ui.button("Искать").clicked() || (resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                                do_search = true;
                            }
                            if searching {
                                ui.spinner();
                                ui.label("Поиск...");
                            }
                        });
                        ui.separator();
                        ui.label(format!("Найдено: {}", results.len()));
                        egui::ScrollArea::vertical().show(ui, |ui| {
                            for r in &results {
                                if ui.button(r.to_string_lossy().to_string()).clicked() {
                                    go_to = Some(r.clone());
                                }
                            }
                        });
                        if ui.button("Закрыть").clicked() {
                            open = false;
                        }
                    });
                if do_search && !query.trim().is_empty() {
                    let root = self.active_panel_mut().current_path.clone();
                    self.active_job = Some(spawn_search_job(root, query.clone()));
                    self.dialog = DialogState::SearchDialog { query, results: Vec::new(), searching: true };
                } else if let Some(found) = go_to {
                    if let Some(job) = &self.active_job {
                        job.cancel_flag.store(true, Ordering::Relaxed);
                    }
                    self.active_job = None;
                    let parent = found.parent().map(|p| p.to_path_buf()).unwrap_or(found.clone());
                    self.active_panel_mut().navigate_to(parent);
                    self.active_group_mut().refresh_active_label();
                    let panel = self.active_panel_mut();
                    if let Some(pos) = panel.entries.iter().position(|e| e.path == found) {
                        panel.cursor = pos;
                    }
                    self.dialog = DialogState::None;
                } else if !open {
                    if let Some(job) = &self.active_job {
                        job.cancel_flag.store(true, Ordering::Relaxed);
                    }
                    self.active_job = None;
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::SearchDialog { query, results, searching };
                }
            }
            DialogState::Properties { path, size, is_dir, readonly, modified } => {
                let mut open = true;
                let mut toggle_ro = false;
                egui::Window::new("Свойства")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(format!("Путь: {}", path.to_string_lossy()));
                        ui.label(format!("Тип: {}", if is_dir { "Папка" } else { "Файл" }));
                        if is_dir && self.active_job.is_some() {
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label("Вычисление размера...");
                            });
                        } else {
                            ui.label(format!("Размер: {}", format_size(size, false, false)));
                        }
                        ui.label(format!("Изменён: {}", modified));
                        ui.label(format!("Только чтение: {}", if readonly { "да" } else { "нет" }));
                        #[cfg(unix)]
                        {
                            if let Ok(meta) = fs::metadata(&path) {
                                use std::os::unix::fs::PermissionsExt;
                                let mode = meta.permissions().mode();
                                ui.label(format!("Права доступа (Unix): {:o}", mode & 0o777));
                            }
                        }
                        ui.separator();
                        let mut ro_copy = readonly;
                        if ui.checkbox(&mut ro_copy, "Только чтение").changed() {
                            toggle_ro = true;
                        }
                        if ui.button("Закрыть").clicked() {
                            open = false;
                        }
                    });
                if toggle_ro {
                    let _ = toggle_readonly(&path);
                    self.reload_both();
                    let new_ro = is_readonly(&path);
                    self.dialog = DialogState::Properties { path, size, is_dir, readonly: new_ro, modified };
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::Properties { path, size, is_dir, readonly, modified };
                }
            }
            DialogState::DriveSelect { which } => {
                let mut open = true;
                let mut chosen: Option<String> = None;
                egui::Window::new(format!("Выбор диска для {}", match which { ActivePanel::Left => "левой панели", ActivePanel::Right => "правой панели" }))
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        for drv in &self.drives {
                            if ui.button(drv).clicked() {
                                chosen = Some(drv.clone());
                            }
                        }
                        ui.separator();
                        if ui.button("Указать свой путь...").clicked() {
                            if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                                chosen = Some(folder.to_string_lossy().to_string());
                            }
                        }
                        if ui.button("Отмена").clicked() {
                            open = false;
                        }
                    });
                if let Some(drv) = chosen {
                    let group = match which {
                        ActivePanel::Left => &mut self.left,
                        ActivePanel::Right => &mut self.right,
                    };
                    group.active_mut().navigate_to(PathBuf::from(drv));
                    group.refresh_active_label();
                    self.dialog = DialogState::None;
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::DriveSelect { which };
                }
            }
            DialogState::BatchRename { paths, mut rule, .. } => {
                let mut open = true;
                let mut apply = false;
                egui::Window::new("Групповое переименование (Ctrl+M)")
                    .collapsible(false)
                    .default_size(Vec2::new(600.0, 500.0))
                    .show(ctx, |ui| {
                        ui.label(format!("Выбрано файлов: {}", paths.len()));
                        ui.horizontal(|ui| {
                            ui.label("Найти:");
                            ui.text_edit_singleline(&mut rule.find);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Заменить на:");
                            ui.text_edit_singleline(&mut rule.replace_with);
                        });
                        ui.checkbox(&mut rule.use_regex, "Использовать регулярные выражения");
                        ui.checkbox(&mut rule.add_counter, "Добавить счётчик");
                        if rule.add_counter {
                            ui.horizontal(|ui| {
                                ui.label("Начать с:");
                                ui.add(egui::DragValue::new(&mut rule.counter_start));
                                ui.label("Цифр:");
                                ui.add(egui::DragValue::new(&mut rule.counter_digits).range(1.0..=6.0));
                            });
                        }
                        ui.separator();
                        ui.label("Предпросмотр:");
                        egui::ScrollArea::vertical().max_height(250.0).show(ui, |ui| {
                            for (i, p) in paths.iter().enumerate() {
                                let original_name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                                let new_name = apply_rename_rule(&original_name, &rule, i as i64);
                                ui.horizontal(|ui| {
                                    ui.label(&original_name);
                                    ui.label("->");
                                    ui.label(RichText::new(&new_name).color(Color32::from_rgb(120, 220, 120)));
                                });
                            }
                        });
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.button("Применить").clicked() {
                                apply = true;
                            }
                            if ui.button("Отмена").clicked() {
                                open = false;
                            }
                        });
                    });
                if apply {
                    let mut errors = Vec::new();
                    for (i, p) in paths.iter().enumerate() {
                        let original_name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                        let new_name = apply_rename_rule(&original_name, &rule, i as i64);
                        if let Some(parent) = p.parent() {
                            let new_path = parent.join(&new_name);
                            if new_path != *p {
                                if let Err(e) = fs::rename(p, &new_path) {
                                    errors.push(format!("{}: {}", original_name, e));
                                }
                            }
                        }
                    }
                    self.reload_both();
                    if errors.is_empty() {
                        self.status_message = format!("Переименовано файлов: {}", paths.len());
                        self.dialog = DialogState::None;
                    } else {
                        self.dialog = DialogState::ErrorMsg { message: errors.join("\n") };
                    }
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    let preview = Vec::new();
                    self.dialog = DialogState::BatchRename { paths, rule, preview };
                }
            }
            DialogState::Favorites => {
                let mut open = true;
                let mut go_to: Option<String> = None;
                let mut remove_idx: Option<usize> = None;
                egui::Window::new("Избранное (Ctrl+D)")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        if self.config.favorites.is_empty() {
                            ui.label("Список избранного пуст. Добавьте текущую папку кнопкой ниже.");
                        }
                        for (i, fav) in self.config.favorites.iter().enumerate() {
                            ui.horizontal(|ui| {
                                if ui.button(fav).clicked() {
                                    go_to = Some(fav.clone());
                                }
                                if ui.small_button("Удалить").clicked() {
                                    remove_idx = Some(i);
                                }
                            });
                        }
                        ui.separator();
                        if ui.button("Добавить текущую папку").clicked() {
                            self.toggle_favorite();
                        }
                        if ui.button("Закрыть").clicked() {
                            open = false;
                        }
                    });
                if let Some(idx) = remove_idx {
                    self.config.favorites.remove(idx);
                    save_config(&self.config);
                }
                if let Some(path) = go_to {
                    self.active_panel_mut().navigate_to(PathBuf::from(path));
                    self.active_group_mut().refresh_active_label();
                    self.dialog = DialogState::None;
                } else if !open {
                    self.dialog = DialogState::None;
                }
            }
            DialogState::Checksum { path, result, algo } => {
                let mut open = true;
                let mut switch_algo: Option<ChecksumAlgo> = None;
                if result.is_none() && self.active_job.is_none() {
                    self.active_job = Some(spawn_checksum_job(path.clone(), algo));
                }
                egui::Window::new("Контрольная сумма")
                    .collapsible(false)
                    .resizable(false)
                    .show(ctx, |ui| {
                        ui.label(format!("Файл: {}", path.to_string_lossy()));
                        ui.horizontal(|ui| {
                            if ui.selectable_label(algo == ChecksumAlgo::Sha256, "SHA-256").clicked() {
                                switch_algo = Some(ChecksumAlgo::Sha256);
                            }
                            if ui.selectable_label(algo == ChecksumAlgo::Md5, "MD5").clicked() {
                                switch_algo = Some(ChecksumAlgo::Md5);
                            }
                        });
                        ui.separator();
                        match &result {
                            Some(hash) => {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(hash).monospace());
                                    if ui.small_button("Копировать").clicked() {
                                        ui.output_mut(|o| o.copied_text = hash.clone());
                                    }
                                });
                            }
                            None => {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label("Вычисление...");
                                });
                            }
                        }
                        if ui.button("Закрыть").clicked() {
                            open = false;
                        }
                    });
                if let Some(new_algo) = switch_algo {
                    if new_algo != algo {
                        if let Some(job) = &self.active_job {
                            job.cancel_flag.store(true, Ordering::Relaxed);
                        }
                        self.active_job = None;
                        self.dialog = DialogState::Checksum { path, result: None, algo: new_algo };
                    } else {
                        self.dialog = DialogState::Checksum { path, result, algo };
                    }
                } else if !open {
                    if let Some(job) = &self.active_job {
                        job.cancel_flag.store(true, Ordering::Relaxed);
                    }
                    self.active_job = None;
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::Checksum { path, result, algo };
                }
            }
            DialogState::Settings { mut theme, mut font, mut columns } => {
                apply_theme_and_font(ctx, theme, font, self.config.font_scale);
                let mut open = true;
                let mut save = false;
                egui::Window::new("Настройки FasdCommander (F9)")
                    .collapsible(false)
                    .resizable(false)
                    .default_size(Vec2::new(520.0, 480.0))
                    .show(ctx, |ui| {
                        ui.label(RichText::new("Тема оформления").strong());
                        ui.add_space(6.0);
                        for t in [AppTheme::Light, AppTheme::Dark, AppTheme::TotalClassic, AppTheme::ScreenshotBlue, AppTheme::Norton] {
                            if ui.selectable_label(theme == t, t.label()).clicked() {
                                theme = t;
                            }
                        }
                        ui.add_space(16.0);

                        ui.label(RichText::new("Шрифт интерфейса").strong());
                        ui.add_space(6.0);
                        for f in [FontChoice::Proportional, FontChoice::Monospace, FontChoice::Compact, FontChoice::Large] {
                            if ui.selectable_label(font == f, f.label()).clicked() {
                                font = f;
                            }
                        }
                        ui.add_space(16.0);

                        ui.label(RichText::new("Размер шрифта (сохраняется автоматически)").strong());
                        ui.horizontal(|ui| {
                            ui.label(format!("{:.0}%", self.config.font_scale * 100.0));
                            ui.label(RichText::new("управляется Ctrl + колесо мыши в любой момент").small().italics());
                        });
                        ui.add_space(16.0);

                        ui.label(RichText::new("Видимые колонки списка файлов").strong());
                        ui.checkbox(&mut columns.ext, "Расширение");
                        ui.checkbox(&mut columns.size, "Размер");
                        ui.checkbox(&mut columns.date, "Дата изменения");
                        ui.checkbox(&mut columns.attr, "Атрибуты");
                        ui.add_space(10.0);
                        ui.label(RichText::new("Если шрифт крупный — лишние колонки можно скрыть, чтобы таблица не \"наезжала\"").small().italics());

                        ui.add_space(20.0);
                        ui.separator();
                        ui.horizontal(|ui| {
                            if ui.add_sized(Vec2::new(140.0, 32.0), egui::Button::new("Сохранить")).clicked() {
                                save = true;
                            }
                            if ui.button("Отмена").clicked() {
                                open = false;
                            }
                        });
                    });
                if save {
                    self.config.theme = theme;
                    self.config.font_choice = font;
                    self.config.columns = columns;
                    save_config(&self.config);
                    self.dialog = DialogState::None;
                } else if !open {
                    self.dialog = DialogState::None;
                } else {
                    self.dialog = DialogState::Settings { theme, font, columns };
                }
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let startup_path: Option<PathBuf> = args.get(1).map(PathBuf::from).filter(|p| p.exists());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 500.0])
            .with_title("FasdCommander"),
        ..Default::default()
    };
    eframe::run_native(
        "FasdCommander",
        options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let mut app = FasdApp::new();
            if let Some(p) = &startup_path {
                let target_dir = if p.is_dir() { p.clone() } else { p.parent().map(|x| x.to_path_buf()).unwrap_or(p.clone()) };
                app.left.active_mut().navigate_to(target_dir);
                app.left.refresh_active_label();
            }
            Ok(Box::new(app))
        }),
    )
}