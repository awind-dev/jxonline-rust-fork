use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use encoding_rs::GBK;
use jx_pak::{file_name_to_id, read_first, read_package_list};

const DEFAULT_ROOT: &str = "/home/serenity/Downloads/Source full JX/JX/swrod3/bin/Client";
const DEFAULT_PATH: &str = r"\settings\武器物理攻击对照表.txt";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), String> {
    let mut root = PathBuf::from(DEFAULT_ROOT);
    let mut list: Option<PathBuf> = None;
    let mut virtual_path = DEFAULT_PATH.to_string();
    let mut out: Option<PathBuf> = None;

    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--root" => {
                root = PathBuf::from(args.next().ok_or("--root needs a directory")?);
            }
            "--list" => {
                list = Some(PathBuf::from(args.next().ok_or("--list needs a file")?));
            }
            "--out" => {
                out = Some(PathBuf::from(args.next().ok_or("--out needs a file")?));
            }
            "--help" | "-h" => {
                println!(
                    "pak-unpack [--root GAME] [--list package.ini] [--out FILE] [\\\\virtual\\\\path]"
                );
                return Ok(());
            }
            other if other.starts_with('-') => return Err(format!("unknown flag {other}")),
            other => virtual_path = other.to_string(),
        }
    }

    let list_path = match list {
        Some(path) => path,
        None => default_list(&root)?,
    };
    let packages = read_package_list(&root, &list_path)?;
    let gbk = encode_virtual_path(&virtual_path)?;
    let id = file_name_to_id(&gbk);
    let (pak_path, bytes) = read_first(&packages, id)?;

    eprintln!(
        "list: {}\npak: {}\nid: {id:#x}\nbytes: {}",
        packages.source.display(),
        pak_path.display(),
        bytes.len()
    );

    let out_path = out.unwrap_or_else(|| default_out(&virtual_path));
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, &bytes).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    eprintln!("wrote: {}", out_path.display());

    if bytes.iter().any(|&b| b == 0) {
        println!("{}", String::from_utf8_lossy(&bytes));
    } else {
        let text = jx_data::decode_text_utf8_first(&bytes);
        print!("{text}");
        if !text.ends_with('\n') {
            println!();
        }
    }
    Ok(())
}

fn default_list(root: &Path) -> Result<PathBuf, String> {
    let config = root.join("config.ini");
    if config.is_file() {
        let text = fs::read_to_string(&config).map_err(|e| e.to_string())?;
        if text.to_ascii_lowercase().contains("[package]") {
            return Ok(config);
        }
    }
    for name in ["packagexp.ini", "package.ini"] {
        let path = root.join(name);
        if path.is_file() {
            return Ok(path);
        }
    }
    Err(format!(
        "no [Package] list under {} (looked for config.ini, packagexp.ini, package.ini)",
        root.display()
    ))
}

fn encode_virtual_path(path: &str) -> Result<Vec<u8>, String> {
    let mut normalized = path.replace('/', "\\");
    if !normalized.starts_with('\\') {
        normalized.insert(0, '\\');
    }
    let (encoded, _, had_errors) = GBK.encode(&normalized);
    if had_errors {
        return Err(format!("path is not GBK-encodable: {path}"));
    }
    Ok(encoded.into_owned())
}

fn default_out(virtual_path: &str) -> PathBuf {
    let name = virtual_path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("unpacked.bin");
    PathBuf::from("out").join(name)
}
