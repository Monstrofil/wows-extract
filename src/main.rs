use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process;

use glob::Pattern;
use wowsunpack::data::idx;
use wowsunpack::data::idx_vfs::IdxVfs;
use wowsunpack::data::wrappers::mmap::MmapPkgSource;
use wowsunpack::vfs::VfsPath;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 5 {
        eprintln!("Usage: wows-extract <idx-dir> <pkg-dir> <out-dir> <pattern>...");
        process::exit(1);
    }

    let idx_dir = PathBuf::from(&args[1]);
    let pkg_dir = PathBuf::from(&args[2]);
    let out_dir = PathBuf::from(&args[3]);
    let patterns: Vec<Pattern> = args[4..]
        .iter()
        .map(|p| Pattern::new(p).expect("invalid glob pattern"))
        .collect();

    // Parse all .idx files in the index directory
    let mut idx_files = Vec::new();
    let entries = fs::read_dir(&idx_dir).unwrap_or_else(|e| {
        eprintln!("Failed to read idx directory {:?}: {}", idx_dir, e);
        process::exit(1);
    });
    for entry in entries {
        let entry = entry.expect("failed to read directory entry");
        let path = entry.path();
        if path.extension().map_or(false, |e| e == "idx") {
            let data = fs::read(&path).unwrap_or_else(|e| {
                eprintln!("Failed to read {:?}: {}", path, e);
                process::exit(1);
            });
            match idx::parse(&data) {
                Ok(f) => {
                    eprintln!("Parsed {:?}", path.file_name().unwrap());
                    idx_files.push(f);
                }
                Err(e) => eprintln!("Warning: failed to parse {:?}: {:?}", path, e),
            }
        }
    }

    if idx_files.is_empty() {
        eprintln!("No .idx files found in {:?}", idx_dir);
        process::exit(1);
    }

    // Build file tree for glob matching
    let file_tree = idx::build_file_tree(&idx_files);
    eprintln!("File tree: {} entries", file_tree.len());

    // Collect matching file paths
    let mut matching: Vec<&str> = file_tree
        .iter()
        .filter(|(_, v)| !matches!(v, idx::VfsEntry::Directory))
        .filter(|(p, _)| patterns.iter().any(|pat| pat.matches(p)))
        .map(|(p, _)| p.as_str())
        .collect();
    matching.sort();

    eprintln!("Matched {} files", matching.len());
    if matching.is_empty() {
        eprintln!("No files matched the given patterns");
        process::exit(1);
    }

    // Create VFS for reading file contents
    let source = MmapPkgSource::new(&pkg_dir);
    let vfs = VfsPath::new(IdxVfs::new(source, &idx_files));

    // Extract each matching file
    let mut count = 0;
    for path in &matching {
        // Strip leading '/' to make path relative -- this is the fix for the
        // upstream wowsunpack bug where PathBuf::join treats absolute paths
        // as replacing the base entirely.
        let relative = path.strip_prefix('/').unwrap_or(path);
        let out_path = out_dir.join(relative);

        let mut file = match vfs.join(path).and_then(|p| p.open_file()) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("  SKIP {}: {}", path, e);
                continue;
            }
        };
        let mut data = Vec::new();
        if let Err(e) = file.read_to_end(&mut data) {
            eprintln!("  SKIP {}: read error: {}", path, e);
            continue;
        }

        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| {
                eprintln!("Failed to create directory {:?}: {}", parent, e);
                process::exit(1);
            });
        }
        fs::write(&out_path, &data).unwrap_or_else(|e| {
            eprintln!("Failed to write {:?}: {}", out_path, e);
            process::exit(1);
        });
        count += 1;
        eprintln!("  {}", relative);
    }

    eprintln!("Done: {} file(s) extracted to {}", count, out_dir.display());
}
