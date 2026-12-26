use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn collect_rs(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, base, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Ok(rel) = path.strip_prefix(base) {
                out.push((rel.to_string_lossy().replace('\\', "/"), path.clone()));
            }
        }
    }
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let catalogue = manifest_dir.join("../../catalogue");
    let catalogue = catalogue.canonicalize().unwrap_or(catalogue);

    let mut files = Vec::new();
    for sub in ["templates", "tests", "solutions"] {
        let dir = catalogue.join(sub);
        println!("cargo:rerun-if-changed={}", dir.display());
        collect_rs(&dir, &catalogue, &mut files);
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut out = String::from("pub static EMBEDDED_FILES: &[(&str, &str)] = &[\n");
    for (key, path) in &files {
        out.push_str(&format!(
            "    ({:?}, include_str!({:?})),\n",
            key,
            path.to_string_lossy()
        ));
    }
    out.push_str("];\n");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(out_dir.join("embedded_assets.rs"), out).expect("write embedded_assets.rs");
}
