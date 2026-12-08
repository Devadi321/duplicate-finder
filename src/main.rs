// Duplicate Finder - find files with identical content and show the wasted space.
// Usage: duplicate-finder <folder>
// Example: duplicate-finder ~/Downloads
// It only LISTS duplicates. It never deletes anything - you decide what to remove.

use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

// FNV-1a 64-bit hash, written by hand: simple, fast, deterministic.
fn fnv1a_hash(path: &Path) -> io::Result<u64> {
    let mut file = File::open(path)?;
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        for &b in &buf[..n] {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    Ok(hash)
}

// True when two files have byte-for-byte identical content.
fn files_equal(a: &Path, b: &Path) -> io::Result<bool> {
    let mut fa = File::open(a)?;
    let mut fb = File::open(b)?;
    let mut ba = [0u8; 8192];
    let mut bb = [0u8; 8192];
    loop {
        let na = fa.read(&mut ba)?;
        let nb = fb.read(&mut bb)?;
        if na != nb {
            return Ok(false);
        }
        if na == 0 {
            return Ok(true);
        }
        if ba[..na] != bb[..nb] {
            return Ok(false);
        }
    }
}

// Collect every regular file under `dir`, skipping symlinks and errors.
fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let ft = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            collect_files(&path, out);
        } else if ft.is_file() {
            out.push(path);
        }
    }
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < 3 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{:.2} {}", size, UNITS[unit])
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let folder = args.get(1).map(|s| s.as_str()).unwrap_or(".");
    let root = Path::new(folder);
    if !root.is_dir() {
        eprintln!("Not a folder: {folder}");
        std::process::exit(1);
    }

    let mut files = Vec::new();
    collect_files(root, &mut files);
    println!("Scanned {} files in {folder}", files.len());

    // Step 1: group by file size. Different sizes can never be duplicates.
    let mut by_size: HashMap<u64, Vec<PathBuf>> = HashMap::new();
    for path in files {
        if let Ok(meta) = fs::metadata(&path) {
            by_size.entry(meta.len()).or_default().push(path);
        }
    }

    // Step 2: same size -> hash the content.
    // Step 3: same hash -> compare bytes to confirm (rules out hash collisions).
    let mut groups: Vec<Vec<PathBuf>> = Vec::new();
    for (_, same_size) in by_size {
        if same_size.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<u64, Vec<PathBuf>> = HashMap::new();
        for path in same_size {
            if let Ok(h) = fnv1a_hash(&path) {
                by_hash.entry(h).or_default().push(path);
            }
        }
        for (_, same_hash) in by_hash {
            if same_hash.len() < 2 {
                continue;
            }
            let first = &same_hash[0];
            let mut confirmed: Vec<PathBuf> = vec![first.clone()];
            for other in &same_hash[1..] {
                if files_equal(first, other).unwrap_or(false) {
                    confirmed.push(other.clone());
                }
            }
            if confirmed.len() > 1 {
                groups.push(confirmed);
            }
        }
    }

    if groups.is_empty() {
        println!("No duplicates found.");
        return;
    }

    let mut wasted: u64 = 0;
    println!();
    println!("Duplicate groups:");
    for group in &groups {
        let size = fs::metadata(&group[0]).map(|m| m.len()).unwrap_or(0);
        wasted += size * (group.len() as u64 - 1);
        println!("\n{} each ({} files):", human_size(size), group.len());
        for path in group {
            println!("  {}", path.display());
        }
    }
    println!(
        "\nWasted space: {} (keep one copy of each, delete the rest)",
        human_size(wasted)
    );
}
