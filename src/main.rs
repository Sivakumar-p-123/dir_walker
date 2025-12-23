use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use walkdir::WalkDir;

#[derive(Debug)]
struct FileInfo {
    path: String,
    size: u64,
    is_dir: bool,
    permissions: u32,
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <directory> [name|size]", args[0]);
        return;
    }

    let dir = &args[1];
    let sort_by = args.get(2).map(|s| s.as_str()).unwrap_or("name");

    let mut files: Vec<FileInfo> = Vec::new();

    for entry in WalkDir::new(dir).into_iter().filter_map(Result::ok) {
        if let Ok(metadata) = fs::metadata(entry.path()) {
            files.push(FileInfo {
                path: entry.path().display().to_string(),
                size: metadata.len(),
                is_dir: metadata.is_dir(),
                permissions: metadata.permissions().mode(),
            });
        }
    }

    match sort_by {
        "size" => files.sort_by_key(|f| f.size),
        _ => files.sort_by(|a, b| a.path.cmp(&b.path)),
    }

    for file in files {
        println!(
            "{} | {:>8} bytes | {} | perms: {:o}",
            file.path,
            file.size,
            if file.is_dir { "DIR " } else { "FILE" },
            file.permissions & 0o777
        );
    }
}
