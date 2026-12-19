//! One-off generator for grader templates and hidden hard-problem tests.
//! Run from repo root: `cargo run --manifest-path grader/tools/gen_rs/Cargo.toml`

use std::fs;
use std::path::PathBuf;
use syn::{Item, ItemFn, ItemImpl, ItemMod};

fn strip_doc_lines(src: &str) -> String {
    src.lines()
        .filter(|l| {
            let t = l.trim_start();
            !(t.starts_with("//!") || t.starts_with("///"))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn replace_fn_body(item: &mut ItemFn) {
    item.block = syn::parse_quote!({ todo!() });
}

fn strip_item(item: &mut Item) {
    match item {
        Item::Fn(f) => replace_fn_body(f),
        Item::Impl(im) => {
            let ItemImpl { items, .. } = im;
            for it in items.iter_mut() {
                if let syn::ImplItem::Fn(f) = it {
                    f.block = syn::parse_quote!({ todo!() });
                }
            }
        }
        Item::Mod(m) => {
            if let Some((_, items)) = &mut m.content {
                for i in items.iter_mut() {
                    strip_item(i);
                }
            }
        }
        _ => {}
    }
}

fn title_from_source(src: &str) -> String {
    for line in src.lines() {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("//!") {
            let rest = rest.trim();
            if !rest.is_empty() {
                return rest.trim_start_matches("LeetCode").trim().to_string();
            }
        }
        if !t.is_empty() && !t.starts_with("/*") && !t.starts_with('*') {
            break;
        }
    }
    "Problem".to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let hard_src = root.join("leetcode/src");
    let hard_templates = root.join("grader/templates/hard");
    let hard_tests = root.join("grader/tests/hard");
    let easy_templates = root.join("grader/templates/easy_medium");
    fs::create_dir_all(&hard_templates)?;
    fs::create_dir_all(&hard_tests)?;
    fs::create_dir_all(&easy_templates)?;

    // ---------- Hard problems ----------
    let mut hard_entries: Vec<(String, String)> = Vec::new();
    let mut files: Vec<PathBuf> = fs::read_dir(&hard_src)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| {
            p.extension().and_then(|s| s.to_str()) == Some("rs")
                && p.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.starts_with('p'))
        })
        .collect();
    files.sort();
    for path in files {
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let src = fs::read_to_string(&path)?;
        let title = title_from_source(&src);
        let cleaned = strip_doc_lines(&src);
        let mut file: syn::File = syn::parse_str(&cleaned)?;

        // Extract test module before stripping it from skeleton.
        let mut tests_item: Option<ItemMod> = None;
        file.items.retain(|item| {
            if let Item::Mod(m) = item {
                if m.ident == "tests" {
                    tests_item = Some(m.clone());
                    return false;
                }
            }
            true
        });

        // Skeleton: strip all function bodies + add header comments.
        let mut skeleton = file.clone();
        for item in &mut skeleton.items {
            strip_item(item);
        }
        let mut header = format!(
            "//! {title}\n//! Implement the `todo!()` bodies below. Do not rename public items or change signatures.\n//! Submit this file under `submissions/hard/{stem}.rs` and run: python3 grader/grade.py grade --track hard --problem {stem}\n"
        );
        let body = prettyplease::unparse(&skeleton);
        header.push_str(&body);
        fs::write(hard_templates.join(format!("{stem}.rs")), header)?;

        // Hidden tests: keep the test module as its own compile-able fixture.
        if let Some(m) = tests_item {
            let mut tf = syn::File {
                shebang: None,
                attrs: Vec::new(),
                items: vec![Item::Mod(m)],
            };
            // prettyplease prints module; keep exact tokens through syn round-trip.
            let _ = &mut tf;
            let test_src = prettyplease::unparse(&tf);
            fs::write(hard_tests.join(format!("{stem}.rs")), test_src)?;
        }
        hard_entries.push((stem, title));
    }

    // ---------- Easy/Medium function templates ----------
    let em_src = root.join("leetcode/easy_medium/src");
    let modules = [
        "arrays",
        "strings_stack",
        "linked",
        "trees",
        "design",
        "graphs",
        "dp",
        "heaps_intervals",
        "backtrack_bit_math",
    ];
    for module in modules {
        let src = fs::read_to_string(em_src.join(format!("{module}.rs")))?;
        let cleaned = strip_doc_lines(&src);
        let file: syn::File = syn::parse_str(&cleaned)?;
        let module_dir = easy_templates.join(module);
        fs::create_dir_all(&module_dir)?;
        for item in file.items {
            if let Item::Fn(f) = item {
                if matches!(f.vis, syn::Visibility::Public(_)) {
                    let name = f.sig.ident.to_string();
                    let mut skel_fn = f.clone();
                    replace_fn_body(&mut skel_fn);
                    let skel_file = syn::File {
                        shebang: None,
                        attrs: Vec::new(),
                        items: vec![Item::Fn(skel_fn)],
                    };
                    let code = prettyplease::unparse(&skel_file);
                    let out = format!(
                        "// Implement this function. It is graded by inserting it into the reference module's hidden tests.\n// You may add `use` statements or private helpers in this file.\n\n{code}"
                    );
                    fs::write(module_dir.join(format!("{name}.rs")), out)?;
                }
            }
        }
    }

    // Write list of hard stems for the Python manifest builder.
    let mut list = String::new();
    for (stem, title) in &hard_entries {
        list.push_str(&format!("{stem}\t{title}\n"));
    }
    fs::write(root.join("grader/tools/hard_list.tsv"), list)?;
    println!(
        "Generated {} hard skeletons/tests and easy_medium function templates",
        hard_entries.len()
    );
    Ok(())
}
