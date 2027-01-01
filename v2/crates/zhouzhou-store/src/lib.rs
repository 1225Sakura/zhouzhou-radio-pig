//! 舟粥电台 v2 的我们自己的数据根与 v1.0.4 → v2 首次迁移。
//! D5A：v1.0.4 当前数据结构保留；安装版数据放 %LOCALAPPDATA%\舟粥电台\data。
//! 首次迁移只读旧目录；先备份，再写暂存目录，校验通过后一次换入。

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP_DIR: &str = "舟粥电台";
pub const DATA_DIR: &str = "data";
pub const BACKUPS_DIR: &str = "backups";
pub const MANIFEST: &str = "migration-v1.json";

pub fn data_dir_for(local_appdata: &Path) -> PathBuf {
    local_appdata.join(APP_DIR).join(DATA_DIR)
}
pub fn app_root_for(local_appdata: &Path) -> PathBuf {
    local_appdata.join(APP_DIR)
}
/// 正式默认数据目录；可用 ZHOUZHOU_DATA_DIR 为自动化/隔离预览覆盖。
pub fn default_data_dir() -> PathBuf {
    if let Ok(v) = std::env::var("ZHOUZHOU_DATA_DIR") {
        if !v.trim().is_empty() {
            return PathBuf::from(v);
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return data_dir_for(Path::new(&local));
        }
    }
    PathBuf::from(DATA_DIR)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationFile {
    pub path: String,
    pub bytes: u64,
    pub sha256: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MigrationManifest {
    pub schema: u32,
    pub migrated_at_ms: u64,
    pub source: String,
    pub backup: String,
    pub data: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub files: Vec<MigrationFile>,
}

#[derive(Debug)]
pub enum MigrationError {
    MissingLegacy(PathBuf),
    SourceIsDestination,
    DestinationNotEmpty(PathBuf),
    SourceChangedDuringCopy,
    InvalidLegacy(String),
    Io(io::Error),
    Json(serde_json::Error),
}
impl fmt::Display for MigrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingLegacy(p) => write!(f, "找不到旧版数据（settings.json）：{}", p.display()),
            Self::SourceIsDestination => write!(f, "源目录与目标数据目录相同"),
            Self::DestinationNotEmpty(p) => {
                write!(f, "目标数据目录已有内容，拒绝覆盖：{}", p.display())
            }
            Self::SourceChangedDuringCopy => {
                write!(f, "迁移期间旧数据发生变化；旧数据未被改动，新数据未安装")
            }
            Self::InvalidLegacy(s) => write!(f, "旧版数据结构无效：{s}"),
            Self::Io(e) => write!(f, "文件错误：{e}"),
            Self::Json(e) => write!(f, "清单 JSON 错误：{e}"),
        }
    }
}
impl std::error::Error for MigrationError {}
impl From<io::Error> for MigrationError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for MigrationError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// 一个确定的迁移计划：源数据根是 v1.0.4 的 server/data 目录。
#[derive(Clone, Debug)]
pub struct MigrationPlan {
    pub app_root: PathBuf,
    pub data_dir: PathBuf,
    pub backup_root: PathBuf,
}

impl MigrationPlan {
    pub fn from_local_appdata(local_appdata: &Path) -> Self {
        let app_root = app_root_for(local_appdata);
        Self {
            data_dir: app_root.join(DATA_DIR),
            backup_root: app_root.join(BACKUPS_DIR),
            app_root,
        }
    }

    /// 显式数据目录（首次向导或隔离测试用）：应用根取数据目录的父目录。
    pub fn for_data_dir(data_dir: &Path) -> Self {
        let app_root = data_dir
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."))
            .to_path_buf();
        Self {
            backup_root: app_root.join(BACKUPS_DIR),
            data_dir: data_dir.to_path_buf(),
            app_root,
        }
    }
}

fn hash_file(path: &Path) -> io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
fn rel_slash(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn collect_files(cur: &Path, out: &mut Vec<PathBuf>) -> Result<(), MigrationError> {
    let mut entries: Vec<_> = fs::read_dir(cur)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let ty = e.file_type()?;
        if ty.is_symlink() {
            return Err(MigrationError::InvalidLegacy(format!(
                "旧数据含符号链接，拒绝迁移：{}",
                e.path().display()
            )));
        }
        if ty.is_dir() {
            collect_files(&e.path(), out)?;
        } else if ty.is_file() {
            out.push(e.path());
        }
    }
    Ok(())
}

fn copy_tree(source: &Path, dest: &Path) -> Result<Vec<MigrationFile>, MigrationError> {
    let mut paths: Vec<PathBuf> = Vec::new();
    collect_files(source, &mut paths)?;
    let mut files = Vec::new();
    for p in &paths {
        let rel = p
            .strip_prefix(source)
            .map_err(|_| MigrationError::InvalidLegacy("路径越出源目录".into()))?;
        let to = dest.join(rel);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(p, &to)?;
        let meta = fs::metadata(p)?;
        let sha = hash_file(p)?;
        let sha2 = hash_file(&to)?;
        if sha != sha2 || fs::metadata(&to)?.len() != meta.len() {
            return Err(MigrationError::SourceChangedDuringCopy);
        }
        files.push(MigrationFile {
            path: rel_slash(source, p),
            bytes: meta.len(),
            sha256: sha,
        });
    }
    Ok(files)
}

fn manifest_after_copy(source: &Path, files: &[MigrationFile]) -> Result<(), MigrationError> {
    for f in files {
        let p = source.join(&f.path);
        let meta = fs::metadata(&p)?;
        if meta.len() != f.bytes || hash_file(&p)? != f.sha256 {
            return Err(MigrationError::SourceChangedDuringCopy);
        }
    }
    Ok(())
}

/// 从旧 v1.0.4 的 server/data 迁移到 %LOCALAPPDATA%\舟粥电台\data。
/// - 旧目录只读，绝不写入；
/// - 先完整备份到 %LOCALAPPDATA%\舟粥电台\backups\pre-migration-<ms>；
/// - 写入同父目录的暂存目录，验证字节数与 SHA-256 后再换入 data；
/// - 目标 data 已有内容时拒绝；清单写 app_root\migration-v1.json。
pub fn migrate_legacy(
    source: &Path,
    local_appdata: &Path,
) -> Result<MigrationManifest, MigrationError> {
    let plan = MigrationPlan::from_local_appdata(local_appdata);
    migrate_legacy_with_plan(source, &plan)
}

/// 与 migrate_legacy 相同的校验/备份/清单流程，但目标由调用方明确指定。
/// 首次向导在 `%LOCALAPPDATA%\舟粥电台\data` 或 `--data-dir` 之间复用此入口。
pub fn migrate_legacy_with_plan(
    source: &Path,
    plan: &MigrationPlan,
) -> Result<MigrationManifest, MigrationError> {
    if !source.join("settings.json").is_file() {
        return Err(MigrationError::MissingLegacy(source.join("settings.json")));
    }
    if let (Ok(a), Ok(b)) = (source.canonicalize(), plan.data_dir.canonicalize()) {
        if a == b {
            return Err(MigrationError::SourceIsDestination);
        }
    }
    if plan.data_dir.exists() && plan.data_dir.read_dir()?.next().is_some() {
        return Err(MigrationError::DestinationNotEmpty(plan.data_dir.clone()));
    }
    fs::create_dir_all(&plan.backup_root)?;
    let now = now_ms();
    let mut backup = plan.backup_root.join(format!("pre-migration-{now}"));
    let mut n = 1;
    while backup.exists() {
        backup = plan.backup_root.join(format!("pre-migration-{now}-{n}"));
        n += 1;
    }
    fs::create_dir_all(&backup)?;
    let mut copied_backup = Vec::new();
    let result = (|| -> Result<MigrationManifest, MigrationError> {
        copied_backup = copy_tree(source, &backup)?;
        // 备份完成后再从备份写数据；中途 source 变化则中止并移除暂存，不换入。
        manifest_after_copy(source, &copied_backup)?;
        let stage = plan
            .app_root
            .join(format!(".data-staging-{now}-{}", std::process::id()));
        if stage.exists() {
            fs::remove_dir_all(&stage)?;
        }
        fs::create_dir_all(&stage)?;
        let copied = copy_tree(&backup, &stage)?;
        manifest_after_copy(&backup, &copied)?;
        if plan.data_dir.exists() {
            fs::remove_dir(&plan.data_dir).ok();
        }
        fs::rename(&stage, &plan.data_dir)?;
        let manifest = MigrationManifest {
            schema: 1,
            migrated_at_ms: now,
            source: source.display().to_string(),
            backup: backup.display().to_string(),
            data: plan.data_dir.display().to_string(),
            file_count: copied.len(),
            total_bytes: copied.iter().map(|f| f.bytes).sum(),
            files: copied,
        };
        let tmp = plan.app_root.join("migration-v1.json.tmp");
        fs::write(&tmp, serde_json::to_vec_pretty(&manifest)?)?;
        fs::rename(&tmp, plan.app_root.join(MANIFEST))?;
        Ok(manifest)
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&backup);
    }
    result
}

pub mod sessions;

/// 临时文件写完后原子替换（同目录 rename）；失败时清理临时文件。
pub fn atomic_write_json(path: &Path, value: &serde_json::Value) -> Result<(), std::io::Error> {
    let tmp = path.with_extension(format!(
        "{}.tmp",
        path.extension().and_then(|s| s.to_str()).unwrap_or("json")
    ));
    let bytes = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
    std::fs::write(&tmp, bytes)?;
    match std::fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(e) => {
            let _ = std::fs::remove_file(&tmp);
            Err(e)
        }
    }
}
pub mod config;
