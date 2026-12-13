use std::env::set_current_dir;
use std::path::{Path, PathBuf};

use diwe::config::load_config;
use serde_yaml::{Mapping, Value as YamlValue};

use crate::init::{InitOptions, Overrides, current_root, init_workspace};
use crate::internal::claude::hook::store::{STARTER_KNOBS, workspace_path_of};
use crate::internal::claude::record::{RECORDS_DIRECTORY, ensure_state_ignore};
use crate::new::{ContentOptions, DocumentCreator, IfExists};

pub const STARTER_BODY: &str = include_str!("../../../templates/claude/enable/starter.md");
pub const TYPED_BODY: &str = include_str!("../../../templates/claude/enable/typed.md");
const QUERIES_BODY: &str = include_str!("../../../templates/claude/enable/queries.md");
const TYPED_CONFIG: &str = include_str!("../../../templates/claude/enable/typed.toml");
const STARTER_CONFIG: &str = include_str!("../../../templates/claude/enable/starter.toml");
const STARTER_SCHEMA: &str = include_str!("../../../templates/claude/enable/schemas/memory.yaml");
const TYPED_KNOBS: &str = "injection:\n  - { heading: \"Decisions:\", filter: { type: decision }, limit: 10 }\n  - { heading: \"Most recently recorded:\", filter: { created: { $exists: true } }, sort: created:-1, limit: 10 }\n";

const TYPED_SCHEMAS: [(&str, &str); 4] = [
    (
        "learning.yaml",
        include_str!("../../../templates/claude/enable/schemas/learning.yaml"),
    ),
    (
        "decision.yaml",
        include_str!("../../../templates/claude/enable/schemas/decision.yaml"),
    ),
    (
        "gotcha.yaml",
        include_str!("../../../templates/claude/enable/schemas/gotcha.yaml"),
    ),
    (
        "topic.yaml",
        include_str!("../../../templates/claude/enable/schemas/topic.yaml"),
    ),
];

pub struct EnableOptions {
    pub typed: bool,
    pub queries: bool,
    pub body: Option<PathBuf>,
    pub config: Option<PathBuf>,
    pub schemas: Vec<PathBuf>,
    pub knobs: Option<PathBuf>,
    pub root: Option<PathBuf>,
}

pub fn enable_memory(options: &EnableOptions) -> i32 {
    let body = match &options.body {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(body) => Some(body),
            Err(_) => {
                eprintln!("error: {} is not a readable file", path.display());
                return 1;
            }
        },
        None => None,
    };
    if body.is_some() && options.typed {
        eprintln!("error: --typed writes its own policy body; drop one of --typed/--body");
        return 1;
    }
    if options.typed && (options.config.is_some() || !options.schemas.is_empty()) {
        eprintln!("error: --typed installs its own ontology; drop --typed or --config/--schema");
        return 1;
    }

    let knobs = match knobs_text(options) {
        Ok(text) => text,
        Err(message) => {
            eprintln!("error: {}", message);
            return 1;
        }
    };

    let config_text = match &options.config {
        Some(path) => match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(_) => {
                eprintln!("error: {} is not a readable file", path.display());
                return 1;
            }
        },
        None => String::new(),
    };
    let mut schema_files: Vec<(String, String)> = Vec::new();
    for path in &options.schemas {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_string())
            .unwrap_or_default();
        if name.is_empty() {
            eprintln!("error: {} has no file name", path.display());
            return 1;
        }
        match std::fs::read_to_string(path) {
            Ok(content) => schema_files.push((name, content)),
            Err(_) => {
                eprintln!("error: {} is not a readable file", path.display());
                return 1;
            }
        }
    }

    if let Some(root) = &options.root
        && (!root.is_dir() || set_current_dir(root).is_err())
    {
        eprintln!("error: {} is not a directory", root.display());
        return 1;
    }

    if !Path::new("iwe.toml").is_file() && !Path::new(".iwe").is_dir() {
        let code = init_workspace(
            &current_root(),
            &InitOptions {
                auto: false,
                dry_run: false,
                use_defaults: true,
                json: false,
                okf: false,
                overrides: Overrides::default(),
            },
        );
        if code != 0 {
            return 1;
        }
        println!(
            "initialized the iwe workspace at {}",
            current_root().display()
        );

        if let Ok(config) = std::fs::read_to_string(".iwe/config.toml")
            && std::fs::write(".iwe/config.toml", iso_date_formats(&config)).is_ok()
        {
            println!("set ISO date and time formats so timestamps compare");
        }
    }

    let config = match load_config() {
        Ok(config) => config,
        Err(_) => {
            eprintln!("error: this workspace's configuration does not parse");
            return 1;
        }
    };
    let workspace = workspace_path_of(&config);
    let extension = config.format.extension();

    if workspace.join(format!("MEMORY.{}", extension)).is_file() {
        eprintln!("already memory-enabled — inspect the policy with `iwe retrieve -k MEMORY`");
        return 2;
    }

    if options.typed {
        let schemas: Vec<(String, String)> = TYPED_SCHEMAS
            .iter()
            .map(|(name, content)| (name.to_string(), content.to_string()))
            .collect();
        if let Some(code) = install_ontology(
            "typed ontology",
            TYPED_CONFIG,
            &schemas,
            &[
                "the typed ontology would overwrite them; enable memory without --typed",
                "and describe the types this store already has in the policy instead",
            ],
        ) {
            return code;
        }
    } else if !config_text.is_empty() || !schema_files.is_empty() {
        if let Some(code) = install_ontology(
            "composed ontology",
            &config_text,
            &schema_files,
            &[
                "drop the clashing tables from --config/--schema, or describe the existing types in the policy instead",
            ],
        ) {
            return code;
        }
    } else if body.is_none() {
        if starter_schema_present() {
            println!("kept the memory schema this workspace already binds");
        } else if ensure_config_file().is_err() {
            eprintln!("error: could not create .iwe/config.toml");
            return 1;
        } else if let Some(code) = install_ontology(
            "starter schema",
            STARTER_CONFIG,
            &[("memory.yaml".to_string(), STARTER_SCHEMA.to_string())],
            &[
                "remove the clashing [schemas.memory] table or .iwe/schemas/memory.yaml and enable again",
            ],
        ) {
            return code;
        }
    } else if config.schemas.is_empty() {
        if body.as_deref().is_some_and(policy_demands_strict) {
            eprintln!(
                "error: this policy tells the agent to pass --strict, but no schema binds in this workspace"
            );
            eprintln!(
                "error: pass this store's schema with --schema, bound in --config, or drop --strict from the policy body"
            );
            return 1;
        }
        println!(
            "no schema installed — `--body` is the existing store's path, and the starter schema describes the starter's shape"
        );
        println!(
            "nothing enforces \"how to write it\" until this store's own schema goes in with --schema, bound in --config (`iwe docs schema`)"
        );
    }

    let policy = match &body {
        Some(body) => body.as_str(),
        None if options.typed => TYPED_BODY,
        None => STARTER_BODY,
    };
    let document = format!("---\n{}---\n\n{}", knobs, policy);

    let config = match load_config() {
        Ok(config) => config,
        Err(_) => {
            eprintln!("error: this workspace's configuration does not parse");
            return 1;
        }
    };
    if !create_document(&config, "MEMORY", &document) {
        return 1;
    }
    println!("wrote the MEMORY.md policy document — memory is on for this workspace");
    ensure_state_ignore();
    if std::fs::remove_dir(".iwe/claude-sessions").is_ok() {
        println!("removed the empty .iwe/claude-sessions directory the retired sweep left behind");
    }
    println!("session records will land under {}", RECORDS_DIRECTORY);

    if options.queries && !workspace.join(format!("queries.{}", extension)).is_file() {
        if !create_document(&config, "queries", QUERIES_BODY) {
            return 1;
        }
        println!("wrote the queries cookbook");
    }

    println!("nothing outside the store was touched; review the files it wrote");
    0
}

fn ensure_config_file() -> std::io::Result<()> {
    let path = Path::new(".iwe/config.toml");
    if path.is_file() {
        return Ok(());
    }
    std::fs::create_dir_all(".iwe")?;
    std::fs::write(path, "")
}

fn policy_demands_strict(body: &str) -> bool {
    body.lines()
        .any(|line| line.contains("iwe ") && line.contains("--strict"))
}

fn starter_schema_present() -> bool {
    let bound = std::fs::read_to_string(".iwe/config.toml")
        .map(|config| config.lines().any(|line| line.trim() == "[schemas.memory]"))
        .unwrap_or(false);
    bound || Path::new(".iwe/schemas/memory.yaml").is_file()
}

fn knobs_text(options: &EnableOptions) -> Result<String, String> {
    let built_in = match options.typed {
        true => TYPED_KNOBS,
        false => STARTER_KNOBS,
    };
    let Some(path) = &options.knobs else {
        return Ok(built_in.to_string());
    };

    let extra = std::fs::read_to_string(path)
        .map_err(|_| format!("{} is not a readable file", path.display()))?;
    let extra = extra.trim_end();
    let parsed: Mapping = serde_yaml::from_str(extra)
        .map_err(|error| format!("--knobs must be a YAML mapping of knobs: {}", error))?;
    if parsed.is_empty() {
        return Err("--knobs must be a YAML mapping of knobs".to_string());
    }

    let mut text = String::new();
    if !parsed.contains_key(YamlValue::String("injection".to_string())) {
        text.push_str(built_in);
    }
    text.push_str(extra);
    text.push('\n');
    Ok(text)
}

fn create_document(config: &diwe::config::Configuration, key: &str, content: &str) -> bool {
    let creator = DocumentCreator::new(config, workspace_path_of(config));
    let prepared = creator.prepare_content(ContentOptions {
        key: key.to_string(),
        content: content.to_string(),
        if_exists: IfExists::Fail,
    });
    let prepared = match prepared {
        Ok(Some(prepared)) => prepared,
        Ok(None) => return true,
        Err(error) => {
            eprintln!("error: {}", error);
            return false;
        }
    };
    match creator.write_document(&prepared) {
        Ok(_) => true,
        Err(error) => {
            eprintln!("error: {}", error);
            false
        }
    }
}

fn install_ontology(
    label: &str,
    config_text: &str,
    schemas: &[(String, String)],
    remedy: &[&str],
) -> Option<i32> {
    let path = Path::new(".iwe/config.toml");
    let before = match std::fs::read_to_string(path) {
        Ok(config) => config,
        Err(_) => {
            eprintln!("error: no .iwe/config.toml to extend");
            return Some(1);
        }
    };

    let mut clashes = Vec::new();
    for table in table_names(config_text) {
        if before
            .lines()
            .any(|line| line.trim() == format!("[{}]", table))
        {
            clashes.push(table);
        }
    }
    for (name, _) in schemas {
        if Path::new(".iwe/schemas").join(name).is_file() {
            clashes.push(format!(".iwe/schemas/{}", name));
        }
    }
    if !clashes.is_empty() {
        eprintln!(
            "error: this workspace already defines: {}",
            clashes.join(" ")
        );
        for line in remedy {
            eprintln!("error: {}", line);
        }
        return Some(1);
    }

    if !config_text.trim().is_empty() {
        let appended = format!("{}{}", before, config_text);
        if std::fs::write(path, &appended).is_err() {
            eprintln!("error: could not write .iwe/config.toml");
            return Some(1);
        }
        if load_config().is_err() {
            std::fs::write(path, &before).ok();
            eprintln!(
                "error: the {} did not parse against this configuration, rolled back",
                label
            );
            return Some(1);
        }
        println!("appended the {} to .iwe/config.toml", label);
    }

    if !schemas.is_empty() {
        if std::fs::create_dir_all(".iwe/schemas").is_err() {
            eprintln!("error: could not create .iwe/schemas");
            return Some(1);
        }
        for (name, content) in schemas {
            if std::fs::write(Path::new(".iwe/schemas").join(name), content).is_err() {
                eprintln!("error: could not write .iwe/schemas/{}", name);
                return Some(1);
            }
            println!("wrote .iwe/schemas/{}", name);
        }
    }

    None
}

fn table_names(config: &str) -> Vec<String> {
    config
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            if !trimmed.starts_with('[') || !trimmed.ends_with(']') {
                return None;
            }
            let inner = trimmed.trim_start_matches('[').trim_end_matches(']').trim();
            (!inner.is_empty()).then(|| inner.to_string())
        })
        .collect()
}

fn iso_date_formats(config: &str) -> String {
    let mut section = String::new();
    let mut out: Vec<String> = Vec::new();
    for line in config.lines() {
        if line.starts_with('[') {
            section = line.trim().to_string();
        }
        if (section == "[markdown]" || section == "[workspace]" || section == "[library]")
            && line.trim_start().starts_with("date_format = ")
        {
            out.push("date_format = \"%Y-%m-%d\"".to_string());
            out.push("time_format = \"%Y-%m-%d %H:%M\"".to_string());
        } else {
            out.push(line.to_string());
        }
    }
    let mut joined = out.join("\n");
    joined.push('\n');
    joined
}
