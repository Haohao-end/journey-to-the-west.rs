//! 反向故障注入門：證明 `tests/compile_fail_trybuild.rs` 的負面试（compile_fail）
//! 對 `Character` 的 `Clone` derive 敏感。
//!
//! 流程：暫時恢復 `#[derive(Clone)]` → 重建 lib → 複合片段必須能編譯
//! （即負面试失敗，門偵測到回歸）→ 恢復原始源碼 → 重建 lib。
//!
//! 注意：`rebuild_lib()` 只刪除靜態庫本身，不碰 `target/debug/build/<pkg>-<hash>/`
//! （其他目標共用構建腳本輸出）與整個 `incremental/`（避免無辜重編全部目標）。

use std::path::PathBuf;
use std::process::Command;

/// 強制從當前源碼重建 lib。
///
/// 只刪靜態庫；cargo 根據 dep-info 哈希自動重編所需的 lib。其他測試目標
/// （chapter_continuity、compile_fail_trybuild 等）的構建腳本輸出在
/// `target/debug/build/<pkg>-<hash>/`，不能刪除。
fn rebuild_lib() -> Result<(), String> {
    let lib = PathBuf::from("target/debug").join("libjourney_to_the_west.rlib");
    if lib.exists() {
        let _ = std::fs::remove_file(&lib);
    }

    let out = Command::new("cargo")
        .args(["build", "--lib"])
        .output()
        .map_err(|e| format!("cargo build failed: {}", e))?;

    if !out.status.success() {
        return Err(format!(
            "cargo build failed\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    Ok(())
}

/// 把 `#[derive(Debug)]` 改成 `#[derive(Debug, Clone)]`（或插入
/// `#[derive(Clone)]`），寫回源碼，並返回**原始**源碼供恢復。
fn inject_clone_derive() -> String {
    let src_path = PathBuf::from("src/world/characters.rs");
    let original = std::fs::read_to_string(&src_path).expect("characters.rs unreadable");

    let lines: Vec<&str> = original.lines().collect();
    let mut derive_idx = None;
    let mut struct_idx = None;

    for (i, line) in lines.iter().enumerate() {
        if line.trim().starts_with("pub struct Character {") {
            struct_idx = Some(i);
            for j in (0..i).rev() {
                if let Some(attr) = lines[j].trim_start().strip_prefix('#') {
                    if attr.contains("derive") {
                        let between: &[&str] = &lines[(j + 1)..i];
                        let belongs_to_character = between.iter().all(|l| {
                            let t = l.trim();
                            !t.starts_with("pub struct") && !t.starts_with("pub enum")
                        });
                        if belongs_to_character {
                            derive_idx = Some(j);
                        }
                        break;
                    }
                }
            }
            break;
        }
    }

    let (injected_src, restored) = match derive_idx {
        Some(idx) => {
            let derive_line = lines[idx].to_string();
            if derive_line.contains("Clone") {
                (derive_line, original.clone())
            } else {
                let modified = derive_line.replace("derive(Debug", "derive(Debug, Clone");
                let mut out = lines.clone();
                out[idx] = &modified;
                (out.join("\n"), original)
            }
        }
        None => {
            let Some(si) = struct_idx else {
                panic!("could not find `pub struct Character` — source layout changed");
            };
            let mut out = lines.to_vec();
            out.insert(si, "#[derive(Clone)]");
            (out.join("\n"), original)
        }
    };

    std::fs::write(&src_path, &injected_src).expect("write failed");
    restored
}

/// 用當前 rlib 編譯負面试片段。
///
/// 返回 `Ok(())` 表示片段**能編譯**（有 Clone —— 故障態，門應偵測到）；
/// `Err` 表示失敗（無 Clone —— 潔淨態）。
fn check_snippet_compiles() -> Result<(), String> {
    let rlib = PathBuf::from("target/debug").join("libjourney_to_the_west.rlib");
    let snippet = PathBuf::from("tests/compile_fail/clone_tang.rs");

    let out = Command::new("rustc")
        .args(["--edition", "2021"])
        .arg("--crate-type")
        .arg("lib")
        .arg(&snippet)
        .arg("--extern")
        .arg(format!("journey_to_the_west={}", rlib.display()))
        .output()
        .map_err(|e| format!("rustc spawn failed: {}", e))?;

    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "snippet failed to compile (no Clone present)\nstderr: {}",
            String::from_utf8_lossy(&out.stderr)
        ))
    }
}

/// 暫時恢復 Clone → 負面试必須失敗（片段能編譯）→ 恢復原始源碼。
#[test]
fn compile_fail_gate_detects_injected_clone() {
    // 故障注入：暫時恢復 Clone derive。
    let original_src = inject_clone_derive();

    // 重建 lib（只刪靜態庫，不破壞其他目標的構建輸出）。
    rebuild_lib().expect("cargo build failed");

    // 有 Clone 時片段必須能編譯 —— 負面试門偵測到回歸。
    check_snippet_compiles().expect(
        "gate not sensitive: snippet still fails to compile even with \
         injected Clone",
    );

    // 恢復原始源碼（即使前面 panic，Drop 也保證恢復）。
    let src_path = PathBuf::from("src/world/characters.rs");
    let guard = RestoreGuard {
        path: src_path,
        original: original_src,
    };
    drop(guard);

    // 用潔淨源碼重建 lib，讓 crate 回到原始狀態。
    rebuild_lib().expect("cargo build failed");
}

/// 確保源碼恢復的 RAII 保護（panic 時也恢復）。
struct RestoreGuard {
    path: PathBuf,
    original: String,
}

impl Drop for RestoreGuard {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.path, &self.original);
    }
}
