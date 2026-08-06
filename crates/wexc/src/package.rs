use std::{
    collections::BTreeMap,
    env, fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
    process,
};

use serde::{Deserialize, Serialize};

// Quality-lint const: WEX_MANIFEST_FILE.
const WEX_MANIFEST_FILE: &str = "wex.json";
// Quality-lint const: WEX_LOCK_FILE.
const WEX_LOCK_FILE: &str = "wex.lock.json";

// Quality-lint const: WEX_PACKAGE_SCHEMA_VERSION.
const WEX_PACKAGE_SCHEMA_VERSION: &str = "wex.package.v1";
// Quality-lint const: WEX_LOCK_SCHEMA_VERSION.
const WEX_LOCK_SCHEMA_VERSION: &str = "wex.lock.v1";

#[derive(Debug, Clone, Deserialize, Serialize)]
// Quality-lint struct: WexPackageManifest.
struct WexPackageManifest {
    #[serde(rename = "schema_version")]
    schema_version: String,
    name: String,
    version: String,
    #[serde(default)]
    dependencies: BTreeMap<String, String>,
    #[serde(rename = "devDependencies", default)]
    dev_dependencies: BTreeMap<String, String>,
    #[serde(default)]
    scripts: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
// Quality-lint struct: LockedPackage.
struct LockedPackage {
    name: String,
    version: String,
    source: String,
    integrity: String,
}

#[derive(Debug, Serialize)]
// Quality-lint struct: WexLockFile.
struct WexLockFile<'a> {
    #[serde(rename = "schema_version")]
    schema_version: &'static str,
    package: &'a str,
    version: &'a str,
    packages: &'a [LockedPackage],
}

// Quality-lint function: run_package_init.
pub fn run_package_init(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc init [--name <name>]";
    let mut name = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--name" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                name = Some(value.clone());
                index += 2;
            }
            _ => return Err(usage.to_string()),
        }
    }
    let cwd = env::current_dir().map_err(|err| format!("Cannot read current directory: {err}"))?;
    let manifest_path = cwd.join(WEX_MANIFEST_FILE);
    if manifest_path.exists() {
        return Err(format!(
            "Wex package manifest `{}` already exists.",
            manifest_path.display()
        ));
    }
    let name = name.unwrap_or_else(|| {
        cwd.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("wex-app")
            .to_string()
    });
    validate_package_name(&name)?;
    let mut scripts = BTreeMap::new();
    scripts.insert(
        "build".to_string(),
        "wexc build-project --config wex-project.json --out dist".to_string(),
    );
    scripts.insert("serve".to_string(), "wexc serve --dir dist".to_string());
    let manifest = WexPackageManifest {
        schema_version: WEX_PACKAGE_SCHEMA_VERSION.to_string(),
        name,
        version: "0.1.0".to_string(),
        dependencies: BTreeMap::new(),
        dev_dependencies: BTreeMap::new(),
        scripts,
    };
    fs::write(&manifest_path, serialize_pretty_json(&manifest)?)
        .map_err(|err| format!("Cannot write Wex package manifest: {err}"))?;
    println!("Created {}", manifest_path.display());
    Ok(())
}

// Quality-lint function: run_package_add.
pub fn run_package_add(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc add [--dev] <package>@<version>";
    let mut dev = false;
    let mut spec = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--dev" | "-D" => {
                dev = true;
                index += 1;
            }
            value if value.starts_with('-') => return Err(usage.to_string()),
            value => {
                if spec.is_some() {
                    return Err(usage.to_string());
                }
                spec = Some(value.to_string());
                index += 1;
            }
        }
    }
    let (package, version) = parse_package_spec(&spec.ok_or_else(|| usage.to_string())?)?;
    let manifest_path = find_wex_manifest(env::current_dir().map_err(|err| {
        format!("Cannot read current directory for Wex package manifest: {err}")
    })?)?;
    let mut manifest = read_wex_manifest(&manifest_path)?;
    if dev {
        manifest.dependencies.remove(&package);
        manifest
            .dev_dependencies
            .insert(package.clone(), version.clone());
    } else {
        manifest.dev_dependencies.remove(&package);
        manifest
            .dependencies
            .insert(package.clone(), version.clone());
    }
    fs::write(&manifest_path, serialize_pretty_json(&manifest)?)
        .map_err(|err| format!("Cannot write Wex package manifest: {err}"))?;
    install_packages(
        manifest_path.parent().unwrap_or_else(|| Path::new(".")),
        &manifest,
        false,
    )?;
    println!(
        "Added {}@{} to {}",
        package,
        version,
        if dev {
            "devDependencies"
        } else {
            "dependencies"
        }
    );
    Ok(())
}

// Quality-lint function: run_package_install.
pub fn run_package_install(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc install [--frozen-lockfile]";
    let mut frozen_lockfile = false;
    for arg in args {
        match arg.as_str() {
            "--frozen-lockfile" => frozen_lockfile = true,
            _ => return Err(usage.to_string()),
        }
    }
    let manifest_path = find_wex_manifest(env::current_dir().map_err(|err| {
        format!("Cannot read current directory for Wex package manifest: {err}")
    })?)?;
    let manifest = read_wex_manifest(&manifest_path)?;
    install_packages(
        manifest_path.parent().unwrap_or_else(|| Path::new(".")),
        &manifest,
        frozen_lockfile,
    )?;
    println!("Installed Wex packages");
    Ok(())
}

// Quality-lint function: run_package_run.
pub fn run_package_run(args: &[String]) -> Result<(), String> {
    let manifest_path = find_wex_manifest(env::current_dir().map_err(|err| {
        format!("Cannot read current directory for Wex package manifest: {err}")
    })?)?;
    let manifest = read_wex_manifest(&manifest_path)?;
    if args.is_empty() {
        for script in manifest.scripts.keys() {
            println!("{script}");
        }
        return Ok(());
    }
    let script = &args[0];
    let script_args = if args.get(1).is_some_and(|arg| arg == "--") {
        &args[2..]
    } else {
        &args[1..]
    };
    run_manifest_script(
        manifest_path.parent().unwrap_or_else(|| Path::new(".")),
        &manifest,
        script,
        script_args,
    )
}

// Quality-lint function: try_run_package_script.
pub fn try_run_package_script(script: &str, args: &[String]) -> Result<bool, String> {
    let cwd = env::current_dir()
        .map_err(|err| format!("Cannot read current directory for script lookup: {err}"))?;
    let Ok(manifest_path) = find_wex_manifest(cwd) else {
        return Ok(false);
    };
    let manifest = read_wex_manifest(&manifest_path)?;
    if !manifest.scripts.contains_key(script) {
        return Ok(false);
    }
    let script_args = if args.first().is_some_and(|arg| arg == "--") {
        &args[1..]
    } else {
        args
    };
    run_manifest_script(
        manifest_path.parent().unwrap_or_else(|| Path::new(".")),
        &manifest,
        script,
        script_args,
    )?;
    Ok(true)
}

// Quality-lint function: install_packages.
fn install_packages(
    project_dir: &Path,
    manifest: &WexPackageManifest,
    frozen_lockfile: bool,
) -> Result<(), String> {
    let locked = lock_packages(manifest);
    let lock_path = project_dir.join(WEX_LOCK_FILE);
    let lock_json = emit_wex_lock_json(manifest, &locked);
    if frozen_lockfile {
        let existing = fs::read_to_string(&lock_path).map_err(|err| {
            format!(
                "Wex install --frozen-lockfile failed: cannot read `{}`: {err}",
                lock_path.display()
            )
        })?;
        if existing != lock_json {
            return Err("Wex install --frozen-lockfile failed: lockfile would change.".to_string());
        }
    } else {
        fs::write(&lock_path, &lock_json)
            .map_err(|err| format!("Cannot write Wex lockfile: {err}"))?;
    }

    let store_dir = project_dir.join(".wex/store");
    let deps_dir = project_dir.join(".wex/deps");
    fs::create_dir_all(&store_dir).map_err(|err| format!("Cannot create Wex store: {err}"))?;
    fs::create_dir_all(&deps_dir)
        .map_err(|err| format!("Cannot create Wex dependency projection: {err}"))?;
    for package in locked {
        let package_store_dir = store_dir.join(format!("{}@{}", package.name, package.version));
        fs::create_dir_all(&package_store_dir)
            .map_err(|err| format!("Cannot create package store entry: {err}"))?;
        fs::write(
            package_store_dir.join("wex-package.json"),
            emit_locked_package_json(&package),
        )
        .map_err(|err| format!("Cannot write package store entry: {err}"))?;
        fs::write(
            deps_dir.join(format!("{}.json", package.name)),
            emit_dependency_projection_json(&package),
        )
        .map_err(|err| format!("Cannot write package projection: {err}"))?;
    }
    Ok(())
}

// Quality-lint function: lock_packages.
fn lock_packages(manifest: &WexPackageManifest) -> Vec<LockedPackage> {
    let mut packages = Vec::new();
    for (name, version) in manifest
        .dependencies
        .iter()
        .chain(manifest.dev_dependencies.iter())
    {
        let source = format!("registry+wex://{name}/{version}");
        let integrity = package_integrity(name, version, &source);
        packages.push(LockedPackage {
            name: name.clone(),
            version: version.clone(),
            source,
            integrity,
        });
    }
    packages.sort_by(|left, right| left.name.cmp(&right.name));
    packages
}

// Quality-lint function: run_manifest_script.
fn run_manifest_script(
    project_dir: &Path,
    manifest: &WexPackageManifest,
    script: &str,
    args: &[String],
) -> Result<(), String> {
    let command = manifest
        .scripts
        .get(script)
        .ok_or_else(|| format!("Wex script `{script}` is not defined."))?;
    let mut path = env::var("PATH").unwrap_or_default();
    let bin_path = project_dir.join(".wex/bin");
    if !path.is_empty() {
        path = format!("{}:{path}", bin_path.display());
    } else {
        path = bin_path.display().to_string();
    }
    let status = process::Command::new("sh")
        .arg("-c")
        .arg(command)
        .arg(script)
        .args(args)
        .current_dir(project_dir)
        .env("PATH", path)
        .env("WEX_PACKAGE_NAME", &manifest.name)
        .env("WEX_PACKAGE_VERSION", &manifest.version)
        .status()
        .map_err(|err| format!("Cannot run Wex script `{script}`: {err}"))?;
    if !status.success() {
        return Err(format!(
            "Wex script `{script}` failed with status {status}."
        ));
    }
    Ok(())
}

// Quality-lint function: find_wex_manifest.
fn find_wex_manifest(mut dir: PathBuf) -> Result<PathBuf, String> {
    loop {
        let candidate = dir.join(WEX_MANIFEST_FILE);
        if candidate.is_file() {
            return Ok(candidate);
        }
        if !dir.pop() {
            return Err(format!(
                "Cannot find `{WEX_MANIFEST_FILE}` in current directory or parents."
            ));
        }
    }
}

// Quality-lint function: read_wex_manifest.
fn read_wex_manifest(path: &Path) -> Result<WexPackageManifest, String> {
    let text = fs::read_to_string(path).map_err(|err| {
        format!(
            "Cannot read Wex package manifest `{}`: {err}",
            path.display()
        )
    })?;
    let manifest: WexPackageManifest = serde_json::from_str(&text).map_err(|err| {
        format!(
            "Cannot parse Wex package manifest `{}`: {err}",
            path.display()
        )
    })?;
    validate_wex_manifest(&manifest)?;
    Ok(manifest)
}

// Quality-lint function: validate_wex_manifest.
fn validate_wex_manifest(manifest: &WexPackageManifest) -> Result<(), String> {
    if manifest.schema_version.trim().is_empty() {
        return Err("Wex package manifest field `schema_version` is required.".to_string());
    }
    if manifest.schema_version != WEX_PACKAGE_SCHEMA_VERSION {
        return Err(format!(
            "Wex package manifest schema `{}` is not supported. Expected `{WEX_PACKAGE_SCHEMA_VERSION}`.",
            manifest.schema_version
        ));
    }
    if manifest.name.trim().is_empty() {
        return Err("Wex package manifest field `name` is required.".to_string());
    }
    validate_package_name(&manifest.name)?;
    if manifest.version.trim().is_empty() {
        return Err("Wex package manifest field `version` is required.".to_string());
    }
    validate_package_version(&manifest.version)?;
    validate_manifest_string_map(&manifest.dependencies, "dependencies")?;
    validate_manifest_string_map(&manifest.dev_dependencies, "devDependencies")?;
    validate_manifest_string_map(&manifest.scripts, "scripts")?;
    Ok(())
}

// Quality-lint function: validate_manifest_string_map.
fn validate_manifest_string_map(map: &BTreeMap<String, String>, key: &str) -> Result<(), String> {
    for (name, value) in map {
        if value.trim().is_empty() {
            return Err(format!(
                "Wex package manifest field `{key}.{name}` must be a non-empty string."
            ));
        }
    }
    Ok(())
}

// Quality-lint function: parse_package_spec.
fn parse_package_spec(spec: &str) -> Result<(String, String), String> {
    let Some((name, version)) = spec.rsplit_once('@') else {
        return Err(format!(
            "Invalid Wex package spec `{spec}`. Expected `<package>@<version>`."
        ));
    };
    validate_package_name(name)?;
    validate_package_version(version)?;
    Ok((name.to_string(), version.to_string()))
}

// Quality-lint function: validate_package_name.
fn validate_package_name(name: &str) -> Result<(), String> {
    let valid = !name.is_empty()
        && name.chars().all(|ch| {
            ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-' || ch == '_' || ch == '/'
        })
        && !name.starts_with('/')
        && !name.ends_with('/')
        && !name.contains("..");
    if valid {
        Ok(())
    } else {
        Err(format!("Invalid Wex package name `{name}`."))
    }
}

// Quality-lint function: validate_package_version.
fn validate_package_version(version: &str) -> Result<(), String> {
    let valid = !version.is_empty()
        && version
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_' | '+'));
    if valid {
        Ok(())
    } else {
        Err(format!("Invalid Wex package version `{version}`."))
    }
}

// Quality-lint function: package_integrity.
fn package_integrity(name: &str, version: &str, source: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    name.hash(&mut hasher);
    version.hash(&mut hasher);
    source.hash(&mut hasher);
    format!("wex-hash-{:016x}", hasher.finish())
}

// Quality-lint function: emit_wex_lock_json.
fn emit_wex_lock_json(manifest: &WexPackageManifest, packages: &[LockedPackage]) -> String {
    serialize_pretty_json(&WexLockFile {
        schema_version: WEX_LOCK_SCHEMA_VERSION,
        package: &manifest.name,
        version: &manifest.version,
        packages,
    })
    .expect("serializing Wex lockfile should not fail")
}

// Quality-lint function: emit_locked_package_json.
fn emit_locked_package_json(package: &LockedPackage) -> String {
    serde_json::to_string(package).expect("serializing locked package should not fail")
}

// Quality-lint function: emit_dependency_projection_json.
fn emit_dependency_projection_json(package: &LockedPackage) -> String {
    format!("{}\n", emit_locked_package_json(package))
}

// Quality-lint function: serialize_pretty_json.
fn serialize_pretty_json<T: Serialize>(value: &T) -> Result<String, String> {
    serde_json::to_string_pretty(value)
        .map(|mut json| {
            json.push('\n');
            json
        })
        .map_err(|err| format!("Cannot serialize Wex JSON: {err}"))
}
