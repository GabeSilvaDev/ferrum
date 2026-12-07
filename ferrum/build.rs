use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");

    declare_migrations_for_rust_analyzer();
}

fn declare_migrations_for_rust_analyzer() {
    let modules: String = migration_files()
        .iter()
        .enumerate()
        .map(|(index, path)| format!("#[path = {path:?}]\nmod migration_{index};\n"))
        .collect();

    let out_dir = env::var("OUT_DIR").expect("cargo sets OUT_DIR for build scripts");
    fs::write(Path::new(&out_dir).join("migrations.rs"), modules).expect("the migration list is writable");
}

fn migration_files() -> Vec<PathBuf> {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR for build scripts");

    let mut files: Vec<PathBuf> = fs::read_dir(Path::new(&manifest_dir).join("database/migrations"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .collect();
    files.sort();

    files
}
