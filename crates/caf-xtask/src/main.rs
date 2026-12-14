use caf_template::config::AppConfigFile;
use caf_template::validation::validate_app_toml;
use clap::{Parser, Subcommand};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(
    name = "xtask",
    about = "CAFramework internal developer and scaffolding tool"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Generate application icons from base SVG
    GenerateIcons,

    /// Codegen frontend and Rust files from app.toml
    Codegen {
        #[arg(short, long, default_value = "app.toml")]
        config: PathBuf,
        #[arg(long)]
        check: bool,
    },
    /// Scaffold a new app from CAFramework base template
    NewApp {
        #[arg(short, long, default_value = "app.toml")]
        config: PathBuf,
        #[arg(short, long)]
        out: PathBuf,
        #[arg(long)]
        with_sample: bool,
        #[arg(long)]
        dry_run: bool,
    },
    /// Run CI quality and architecture guards
    Guard {
        #[arg(long)]
        only: Option<String>,
    },
    /// Validate app.toml config schema (preferred)
    Validate {
        #[arg(short, long, default_value = "app.toml")]
        config: PathBuf,
    },
    /// Validate app.toml config schema (alias for validate, deprecated)
    Check {
        #[arg(short, long, default_value = "app.toml")]
        config: PathBuf,
    },
    /// Generate JSON schema for app.toml
    Schema {
        #[arg(short, long, default_value = "docs/contracts/app-toml.schema.json")]
        out: PathBuf,
    },
    /// Run local GCC Billing Hub mock server
    GccMock {
        #[arg(short, long, default_value_t = 8888)]
        port: u16,
    },
    /// Manage build variants (A-02)
    Variant {
        #[command(subcommand)]
        command: variant_cmd::VariantCommand,
    },
}

fn load_and_validate_config(path: &Path) -> Result<AppConfigFile, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    let root = path.parent().unwrap_or_else(|| Path::new("."));
    match validate_app_toml(&content, Some(root)) {
        Ok(cfg) => Ok(cfg),
        Err(errs) => {
            let mut msg = format!("Validation failed with {} error(s):\n", errs.len());
            for e in errs {
                msg.push_str(&format!("  {}\n", e));
            }
            Err(msg.into())
        }
    }
}

fn run_validate(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = load_and_validate_config(config_path)?;
    println!("app.toml validation succeeded for {}", cfg.app.name);
    Ok(())
}

fn run_schema(out_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let schema_json = caf_template::schema::generate_app_config_schema();
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(out_path, schema_json)?;
    println!("JSON Schema successfully written to {:?}", out_path);
    Ok(())
}

fn run_codegen(config_path: &Path, check: bool) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = load_and_validate_config(config_path)?;
    let root = config_path.parent().unwrap_or_else(|| Path::new("."));

    // 1. Generate TS Bindings (commands.rs)
    if !check {
        crate::codegen::ts_bindings::generate_bindings(root)?;
    }

    // 2. Run caf-template codegen
    caf_template::codegen::run_codegen_on_root(root, &cfg, check)?;

    if check {
        println!("Codegen check passed: all generated files are up to date.");
    } else {
        println!("Codegen completed successfully for {}", cfg.app.name);
    }
    Ok(())
}

fn run_generate_icons() -> Result<(), Box<dyn std::error::Error>> {
    println!("Generating icons from app-icon.svg (stub)");
    Ok(())
}

/// Berkas yang boleh sudah ada di folder tujuan (repo kosong yang baru dibuat di GitHub).
/// Berkas ini tidak ditimpa.
const PREEXISTING_OK: &[&str] = &[
    ".git",
    ".gitattributes",
    ".gitignore",
    "README.md",
    "LICENSE",
];

/// Ekstensi biner: disalin apa adanya tanpa penggantian nama.
const BINARY_EXT: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "webp", "ico", "icns", "bmp", "svgz", "woff", "woff2", "ttf",
    "otf", "zip", "gz", "jar", "apk", "aab", "idsig", "keystore", "jks", "db", "sqlite", "wasm",
    "exe", "dll", "so", "dylib", "pdf",
];

/// Nama yang wajib tetap (kunci konfigurasi framework), dilindungi dari penggantian nama.
const PROTECTED: &[&str] = &["caframework_version", "caframeworkVersion"];

/// Ganti identitas template (CAFramework) dengan identitas aplikasi baru.
/// Urutan penting: identifier lengkap dulu, lalu nama, lalu kode `CAF` sebagai token utuh
/// (supaya "CAForge" tidak ikut berubah menjadi "<KODE>orge").
fn rename_identity(text: &str, cfg: &AppConfigFile) -> String {
    let mut s = text.to_string();
    for (i, p) in PROTECTED.iter().enumerate() {
        s = s.replace(p, &format!("\u{0}P{i}\u{0}"));
    }
    let upper_slug = cfg.app.slug.to_uppercase().replace('-', "_");
    s = s
        .replace("com.fathforce.caframework", &cfg.app.identifier)
        .replace("CAFramework", &cfg.app.name)
        .replace("CAFRAMEWORK", &upper_slug)
        .replace("caframework", &cfg.app.slug);
    s = replace_token(&s, "CAF", &cfg.app.code);
    for (i, p) in PROTECTED.iter().enumerate() {
        s = s.replace(&format!("\u{0}P{i}\u{0}"), p);
    }
    s
}

/// Ganti `from` hanya bila berdiri sendiri (tidak diapit huruf/angka), misal `CAF_DATA_DIR`.
fn replace_token(s: &str, from: &str, to: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(pos) = s[i..].find(from) {
        let at = i + pos;
        let end = at + from.len();
        let before_ok = at == 0 || !bytes[at - 1].is_ascii_alphanumeric();
        let after_ok = end >= bytes.len() || !bytes[end].is_ascii_alphanumeric();
        out.push_str(&s[i..at]);
        out.push_str(if before_ok && after_ok { to } else { from });
        i = end;
    }
    out.push_str(&s[i..]);
    out
}

fn template_files(template_root: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // Termasuk berkas baru yang belum di-commit (tapi tetap menghormati .gitignore).
    let output = std::process::Command::new("git")
        .args(["ls-files", "--cached", "--others", "--exclude-standard"])
        .current_dir(template_root)
        .output()?;
    if !output.status.success() {
        return Err(format!(
            "git ls-files gagal di {:?}: {}",
            template_root,
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let mut files: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}

fn skip_template_file(rel: &str, with_sample: bool) -> bool {
    let rel = rel.replace('\\', "/");
    let skipped_prefix = [
        ".git/",
        "target/",
        "dist/",
        "gen/",
        "build/bin/",
        "frontend/node_modules",
        "frontend/.svelte-kit",
        "frontend/build",
        "Claude outputs/",
    ];
    if skipped_prefix.iter().any(|p| rel.starts_with(p))
        || rel.contains("evidence")
        || rel.ends_with(".apk")
        || rel.ends_with(".idsig")
    {
        return true;
    }
    // Contoh modul/halaman hanya disertakan dengan --with-sample. Fixture tes tetap disalin,
    // karena tes di aplikasi baru membutuhkannya.
    !with_sample && rel.split('/').any(|seg| seg.starts_with("sample"))
}

fn run_new_app(
    config_path: &Path,
    out_dir: &Path,
    with_sample: bool,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = load_and_validate_config(config_path)?;
    println!(
        "Scaffolding new app '{}' ({}) into {:?}",
        cfg.app.name, cfg.app.slug, out_dir
    );

    // Folder tujuan boleh berisi repo kosong (.git, README, LICENSE, ...), tidak lebih.
    let mut preexisting = std::collections::HashSet::new();
    if out_dir.exists() {
        for entry in out_dir.read_dir()? {
            let name = entry?.file_name().to_string_lossy().to_string();
            if !PREEXISTING_OK.contains(&name.as_str()) {
                return Err(format!(
                    "Target directory {:?} is not empty (found {name:?}). Only {PREEXISTING_OK:?} may exist.",
                    out_dir
                )
                .into());
            }
            preexisting.insert(name);
        }
    }

    let template_root = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => {
            let p = PathBuf::from(dir);
            p.parent()
                .and_then(|p| p.parent())
                .map(|p| p.to_path_buf())
                .unwrap_or_else(|| PathBuf::from("."))
        }
        Err(_) => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };

    let files: Vec<String> = template_files(&template_root)?
        .into_iter()
        .filter(|rel| !skip_template_file(rel, with_sample))
        .collect();

    if dry_run {
        println!("Dry run: {} files would be written.", files.len());
        if !preexisting.is_empty() {
            let mut kept: Vec<_> = preexisting.iter().collect();
            kept.sort();
            println!("Existing files kept: {kept:?}");
        }
        return Ok(());
    }
    fs::create_dir_all(out_dir)?;

    let mut written = 0usize;
    for rel_str in &files {
        let path = template_root.join(rel_str);
        if !path.is_file() {
            continue; // terhapus di working tree
        }
        let dest_rel = rename_identity(rel_str, &cfg);
        let top = dest_rel.split('/').next().unwrap_or_default();
        if preexisting.contains(top) {
            continue; // jangan timpa README/LICENSE/.gitattributes milik repo tujuan
        }
        let dest = out_dir.join(&dest_rel);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        let text = if BINARY_EXT.contains(&ext.as_str()) {
            None
        } else {
            fs::read_to_string(&path).ok()
        };
        match text {
            Some(content) => fs::write(&dest, rename_identity(&content, &cfg))?,
            None => {
                fs::copy(&path, &dest)?;
            }
        }
        written += 1;
    }

    let build_dir = out_dir.join("frontend/build");
    fs::create_dir_all(&build_dir)?;
    if !build_dir.join("index.html").exists() {
        fs::write(
            build_dir.join("index.html"),
            format!(
                "<!DOCTYPE html><html><head><title>{}</title></head><body><div id=\"app\"></div></body></html>",
                cfg.app.name
            ),
        )?;
    }

    // Logo milik aplikasi baru (relatif terhadap app.toml-nya) menggantikan logo template.
    let config_dir = config_path.parent().unwrap_or_else(|| Path::new("."));
    let own_logo = config_dir.join(&cfg.brand.logo);
    if own_logo.is_file() {
        let dest = out_dir.join(&cfg.brand.logo);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        if fs::canonicalize(&own_logo).ok() != fs::canonicalize(&dest).ok() {
            fs::copy(&own_logo, &dest)?;
        }
    }

    fs::copy(config_path, out_dir.join("app.toml"))?;
    run_codegen(&out_dir.join("app.toml"), false)?;

    println!(
        "Successfully scaffolded {} at {:?} ({written} files)",
        cfg.app.name, out_dir
    );
    Ok(())
}

mod codegen;
pub mod gcc_mock;
mod guard;
mod scanner;
pub mod variant_cmd;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::GenerateIcons => run_generate_icons(),
        Commands::Validate { config } => run_validate(&config),
        Commands::Check { config } => {
            eprintln!("warning: 'check' is deprecated; use 'validate' instead.");
            run_validate(&config)
        }
        Commands::Schema { out } => run_schema(&out),
        Commands::Codegen { config, check } => run_codegen(&config, check),
        Commands::NewApp {
            config,
            out,
            with_sample,
            dry_run,
        } => run_new_app(&config, &out, with_sample, dry_run),
        Commands::Guard { only } => guard::run_guard(only.as_deref()),
        Commands::GccMock { port } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(gcc_mock::run_mock_server(port))
        }
        Commands::Variant { command } => {
            let root = std::env::current_dir()?;
            variant_cmd::run_variant_cmd(&command, &root)
        }
    }
}

#[cfg(test)]
mod new_app_tests {
    use super::*;

    fn cfg() -> AppConfigFile {
        let src =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app.toml"))
                .expect("app.toml");
        let mut c: AppConfigFile = toml::from_str(&src).expect("parse app.toml");
        c.app.name = "CAForge".into();
        c.app.slug = "caforge".into();
        c.app.code = "CFG".into();
        c.app.identifier = "com.fathforce.caforge".into();
        c
    }

    #[test]
    fn rename_keeps_new_name_intact_and_replaces_tokens() {
        let c = cfg();
        let out = rename_identity(
            "CAFramework com.fathforce.caframework caframework-theme CAF_DATA_DIR CAFRAMEWORK_COLD_START_MS CAFE caframework_version",
            &c,
        );
        assert_eq!(
            out,
            "CAForge com.fathforce.caforge caforge-theme CFG_DATA_DIR CAFORGE_COLD_START_MS CAFE caframework_version"
        );
        // Nama baru yang diawali "CAF" tidak boleh dirusak oleh penggantian kode.
        assert_eq!(rename_identity("CAFramework", &c), "CAForge");
    }

    #[test]
    fn skips_build_outputs_and_samples() {
        assert!(skip_template_file("frontend/node_modules/x.js", true));
        assert!(skip_template_file("Claude outputs/a.md", true));
        assert!(skip_template_file("app-v1.apk.idsig", true));
        assert!(skip_template_file(
            "docs/examples/modules/sample-module/module.toml",
            false
        ));
        assert!(!skip_template_file(
            "docs/examples/modules/sample-module/module.toml",
            true
        ));
        assert!(!skip_template_file(
            "crates/caf-template/tests/fixtures/p13_cycle_1.toml",
            false
        ));
    }
}
