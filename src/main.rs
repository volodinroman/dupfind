use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashSet};
use std::env;
use std::fs::{self, File};
use std::io::{BufReader, Read, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

fn parse_args() -> (String, Option<HashSet<String>>, Option<PathBuf>) {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut root = ".".to_string();
    let mut extensions: HashSet<String> = HashSet::new();
    let mut out_path: Option<PathBuf> = None;
    let mut index = 0;

    if let Some(first) = args.first() {
        if !first.starts_with("--") {
            root = first.clone();
            index = 1;
        }
    }

    while index < args.len() {
        match args[index].as_str() {
            "--ext" => {
                if index + 1 >= args.len() {
                    eprintln!("Missing value for --ext");
                    std::process::exit(1);
                }

                for ext in args[index + 1].split(',') {
                    let clean = ext.trim().trim_start_matches('.').to_lowercase();
                    if !clean.is_empty() {
                        extensions.insert(clean);
                    }
                }
                index += 2;
            }
            "--out" => {
                if index + 1 >= args.len() {
                    eprintln!("Missing value for --out");
                    std::process::exit(1);
                }
                out_path = Some(PathBuf::from(&args[index + 1]));
                index += 2;
            }
            unknown => {
                eprintln!(
                    "Unknown argument: {}\nUsage: dupfind [path] [--ext jpg,png] [--ext txt] [--out result.txt]",
                    unknown
                );
                std::process::exit(1);
            }
        }
    }

    let exts = if extensions.is_empty() {
        None
    } else {
        Some(extensions)
    };

    (root, exts, out_path)
}

fn extension_allowed(path: &Path, exts: Option<&HashSet<String>>) -> bool {
    match exts {
        None => true,
        Some(allowed) => path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| allowed.contains(&e.to_lowercase()))
            .unwrap_or(false),
    }
}

fn collect_files(root: &Path, exts: Option<&HashSet<String>>) -> Vec<PathBuf> {
    WalkDir::new(root)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .filter(|entry| {
            fs::symlink_metadata(entry.path())
                .map(|meta| meta.file_type().is_file())
                .unwrap_or(false)
        })
        .filter(|entry| extension_allowed(entry.path(), exts))
        .map(|entry| entry.path().to_path_buf())
        .collect()
}

fn hash_file(path: &Path) -> std::io::Result<String> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0_u8; 8192];

    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }

    Ok(format!("{:x}", hasher.finalize()))
}

fn format_duplicates_output(duplicates: &[Vec<PathBuf>]) -> String {
    let mut output = String::new();
    for (index, group) in duplicates.iter().enumerate() {
        output.push_str(&format!("Duplicates {}:\n", index + 1));
        for path in group {
            output.push_str(&format!("  {}\n", path.display()));
        }
        if index + 1 != duplicates.len() {
            output.push('\n');
        }
    }
    output
}

fn main() {
    let (root_arg, allowed_exts, out_path) = parse_args();
    let root = Path::new(&root_arg);

    if !root.exists() {
        eprintln!("Path does not exist: {}", root.display());
        std::process::exit(1);
    }

    let files = collect_files(root, allowed_exts.as_ref());
    if files.is_empty() {
        println!("No files found.");
        return;
    }

    let progress = ProgressBar::new(files.len() as u64);
    let style = ProgressStyle::with_template(
        "{spinner:.green} [{bar:40.green/black}] {pos}/{len} files",
    )
    .unwrap()
    .progress_chars("█▉▊▋▌▍▎▏ ");
    progress.set_style(style);

    let hashed: Vec<(String, PathBuf)> = files
        .par_iter()
        .filter_map(|path| {
            if !fs::symlink_metadata(path)
                .map(|meta| meta.file_type().is_file())
                .unwrap_or(false)
            {
                progress.inc(1);
                return None;
            }

            let result = hash_file(path)
                .map(|hash| (hash, path.clone()))
                .map_err(|err| (path.clone(), err));
            progress.inc(1);
            match result {
                Ok(item) => Some(item),
                Err((failed_path, err)) => {
                    eprintln!("Failed to hash {}: {}", failed_path.display(), err);
                    None
                }
            }
        })
        .collect();

    progress.finish_and_clear();

    let mut groups: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for (hash, path) in hashed {
        groups.entry(hash).or_default().push(path);
    }

    let mut duplicates: Vec<Vec<PathBuf>> = groups
        .into_values()
        .filter(|paths| paths.len() > 1)
        .map(|mut paths| {
            paths.sort();
            paths
        })
        .collect();

    duplicates.sort_by(|a, b| a[0].cmp(&b[0]));

    if duplicates.is_empty() {
        println!("No duplicates found.");
        return;
    }

    let output = format_duplicates_output(&duplicates);

    if let Some(path) = out_path {
        match File::create(&path).and_then(|mut file| file.write_all(output.as_bytes())) {
            Ok(_) => {
                println!("Saved result to {}", path.display());
            }
            Err(err) => {
                eprintln!("Failed to write output file {}: {}", path.display(), err);
                std::process::exit(1);
            }
        }
    } else {
        print!("{}", output);
    }
}
