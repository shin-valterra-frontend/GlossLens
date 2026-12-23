//! Installer for a PC without anything on it. Copies the folder `GlossLens` that lies next to this file, adds shortcuts and an
//! entry under Windows' installed apps. The copy keeps this program as its own uninstaller.
//!   Cai-GlossLens.exe [--to DIR] [--yes] [--plain]      --plain: no shortcuts, no entry
//!   Go-GlossLens.exe  --uninstall [--yes]
use std::{fs, io::{self, Read, Write}, path::{Path, PathBuf}, process::Command, time::Instant};

const KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\GlossLensRealTime";
#[link(name = "kernel32")] extern "system" { fn SetConsoleOutputCP(cp: u32) -> i32; fn GetDiskFreeSpaceExW(p: *const u16, free: *mut u64, total: *mut u64, all: *mut u64) -> i32; }

type Res<T> = Result<T, String>;
fn run(c: &str, a: &[&str]) -> Option<String> { Command::new(c).args(a).output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()) }
fn ask(q: &str, yes: bool) -> bool { if yes { return true; } print!("{q} (c = có, k = không): "); let _ = io::stdout().flush(); let mut s = String::new(); let _ = io::stdin().read_line(&mut s); matches!(s.trim().to_lowercase().as_str(), "c" | "co" | "có" | "y" | "yes") }
fn list(d: &Path, out: &mut Vec<(PathBuf, u64)>) -> io::Result<()> { for e in fs::read_dir(d)? { let e = e?; if e.file_type()?.is_dir() { list(&e.path(), out)? } else { out.push((e.path(), e.metadata()?.len())) } } Ok(()) }
fn free(p: &Path) -> Option<u64> { let w: Vec<u16> = p.ancestors().find(|a| a.is_dir())?.to_str()?.encode_utf16().chain([0]).collect(); let mut f = 0; (unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut f, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(f) }
/// Shortcuts through PowerShell; paths travel as environment variables, so no quoting can go wrong.
fn shortcuts(dir: &Path, add: bool) { let s = if add {
        "$w=New-Object -ComObject WScript.Shell; foreach($d in 'Desktop','Programs'){ $s=$w.CreateShortcut((Join-Path ([Environment]::GetFolderPath($d)) 'GlossLens.lnk')); $s.TargetPath=Join-Path $env:KD_DIR 'glosslens.exe'; $s.WorkingDirectory=$env:KD_DIR; $s.IconLocation=Join-Path $env:KD_DIR 'assets\\glosslens.ico'; $s.Save() }"
    } else { "$w=New-Object -ComObject WScript.Shell; foreach($d in 'Desktop','Programs'){ $p=Join-Path ([Environment]::GetFolderPath($d)) 'GlossLens.lnk'; if((Test-Path $p) -and $w.CreateShortcut($p).TargetPath -eq (Join-Path $env:KD_DIR 'glosslens.exe')){ Remove-Item $p } }" };
    let _ = Command::new("powershell").args(["-NoProfile", "-Command", s]).env("KD_DIR", dir).status(); }

fn install(to: Option<PathBuf>, yes: bool, plain: bool) -> Res<()> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?; let from = me.parent().unwrap().join("GlossLens");
    if !from.join("glosslens.exe").is_file() { return Err("Không thấy thư mục GlossLens nằm cạnh file cài đặt này.".into()); }
    let to = to.unwrap_or_else(|| PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| "C:\\".into())).join("Programs").join("GlossLens"));
    println!("Cài GlossLens vào {}\n", to.display());
    let build: u32 = run("cmd", &["/c", "ver"]).and_then(|v| v.split("10.0.").nth(1)?.split(['.', ']']).next()?.parse().ok()).unwrap_or(0);
    if build < 22000 { println!("! App được làm cho Windows 11. Máy này là bản {build}, có thể không chạy."); }
    match run("nvidia-smi", &["--query-gpu=memory.total", "--format=csv,noheader,nounits"]).and_then(|s| s.lines().filter_map(|l| l.trim().parse::<u32>().ok()).max()) {
        None => { println!("! Không thấy card NVIDIA. Phần nghe của app cần card NVIDIA nên app sẽ không dịch được trên máy này."); if !ask("Vẫn cài?", yes) { return Err("Đã dừng, chưa cài gì.".into()); } }
        Some(m) if m < 11500 => println!("! Card có {} GB bộ nhớ. App cần khoảng 12 GB; ít hơn thì vẫn chạy nhưng dịch chậm.", (m + 512) / 1024),
        Some(m) => println!("Card NVIDIA {} GB: đủ dùng.", (m + 512) / 1024),
    }
    let mut files = vec![]; list(&from, &mut files).map_err(|e| e.to_string())?;
    // A file already there with the same size is kept, so a broken copy can simply be started again.
    let todo: Vec<_> = files.iter().filter(|(p, n)| *n < 50_000_000 || fs::metadata(to.join(p.strip_prefix(&from).unwrap())).map_or(true, |m| m.len() != *n)).collect();
    let need: u64 = todo.iter().map(|f| f.1).sum(); if free(&to).is_some_and(|f| f < need + 1_000_000_000) { return Err(format!("Ổ đĩa không đủ chỗ, cần trống {} GB.", need / 1_000_000_000 + 1)); }
    let (mut done, t0, mut shown) = (0u64, Instant::now(), 0u64); let mut buf = vec![0u8; 8 << 20];
    for (p, _) in todo { let rel = p.strip_prefix(&from).unwrap();
        if to.join(rel).is_file() && (rel.starts_with("data") || rel.starts_with("terminology")) { continue; }   // the user's own words and choices
        let dst = to.join(rel); fs::create_dir_all(dst.parent().unwrap()).map_err(|e| e.to_string())?; let tmp = PathBuf::from(format!("{}.part", dst.display()));
        let copy = (|| -> io::Result<()> { let (mut a, mut b) = (fs::File::open(p)?, fs::File::create(&tmp)?);
            loop { let n = a.read(&mut buf)?; if n == 0 { break; } b.write_all(&buf[..n])?; done += n as u64; let pc = done * 100 / need.max(1); if pc != shown { shown = pc; print!("\rĐang chép {pc}%   "); let _ = io::stdout().flush(); } }
            drop(b); fs::rename(&tmp, &dst) })();
        if let Err(e) = copy { return Err(format!("Không chép được {}: {e}. Nếu app đang mở thì tắt đi rồi chạy lại file cài đặt.", rel.display())); }
    }
    println!("\rĐã chép {:.1} GB trong {} giây.", done as f64 / 1e9, t0.elapsed().as_secs());
    let un = to.join("Go-GlossLens.exe"); fs::copy(&me, &un).map_err(|e| e.to_string())?;
    if !plain { shortcuts(&to, true); let (d, u) = (to.display().to_string(), format!("\"{}\" --uninstall", un.display()));
        for (n, v) in [("DisplayName", "GlossLens"), ("DisplayIcon", &format!("{d}\\assets\\glosslens.ico")), ("InstallLocation", &d), ("UninstallString", &u)] { let _ = run("reg", &["add", KEY, "/v", n, "/d", v, "/f"]); } }
    println!("\nXong. Mở GlossLens trên màn hình để dùng."); Ok(())
}

fn uninstall(yes: bool) -> Res<()> {
    let me = std::env::current_exe().map_err(|e| e.to_string())?; let dir = me.parent().unwrap().to_path_buf();
    if !dir.join("glosslens.exe").is_file() || !dir.join("glass.tokens.toml").is_file() { return Err("Đây không phải thư mục đã cài GlossLens.".into()); }
    if !ask(&format!("Gỡ GlossLens khỏi {}? File thuật ngữ và cài đặt của bạn cũng bị xóa.", dir.display()), yes) { return Err("Đã dừng, chưa gỡ gì.".into()); }
    // The exe first: Windows refuses while the app is open, and then nothing has been touched yet. Only names this installer made are removed.
    fs::remove_file(dir.join("glosslens.exe")).map_err(|_| "App đang mở. Hãy tắt app rồi gỡ lại.".to_string())?;
    for n in ["python", "cuda", "ollama", "models", "workers", "assets", "terminology", "data"] { let p = dir.join(n); if p.is_dir() { fs::remove_dir_all(&p).map_err(|e| format!("{}: {e}", p.display()))?; } }
    for n in ["runtime.toml", "glass.tokens.toml", "DOC-TRUOC.txt"] { let _ = fs::remove_file(dir.join(n)); }
    shortcuts(&dir, false); let _ = run("reg", &["delete", KEY, "/f"]);
    // This program cannot delete itself while it runs. rmdir without /s only removes an empty folder.
    let _ = Command::new("cmd").args(["/c", "ping -n 3 127.0.0.1 >nul & del Go-GlossLens.exe & cd .. & rmdir \"%KD_DIR%\""]).env("KD_DIR", &dir).current_dir(&dir).spawn();
    println!("Đã gỡ."); Ok(())
}

fn main() {
    unsafe { SetConsoleOutputCP(65001); }
    let a: Vec<String> = std::env::args().skip(1).collect(); let has = |s: &str| a.iter().any(|x| x == s);
    let to = a.iter().position(|x| x == "--to").and_then(|i| a.get(i + 1)).map(PathBuf::from); let yes = has("--yes");
    let r = if has("--uninstall") { uninstall(yes) } else { install(to, yes, has("--plain")) };
    if let Err(e) = &r { println!("\n{e}"); }
    if !yes { print!("\nNhấn Enter để đóng."); let _ = io::stdout().flush(); let _ = io::stdin().read_line(&mut String::new()); }
    std::process::exit(r.is_err() as i32);
}
