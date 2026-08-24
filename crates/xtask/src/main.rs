//! Project task runner for local development and deployment builds.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

fn main() {
    if let Err(err) = run(env::args().skip(1).collect()) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let Some(command) = args.first() else {
        return Err(usage());
    };
    let options = TaskOptions::parse(&args[1..])?;
    match command.as_str() {
        "deploy" => deploy(&options),
        "run-dev" => run_dev(&options),
        "run-prod" => run_prod(&options),
        "--help" | "-h" | "help" => {
            println!("{}", usage());
            Ok(())
        }
        _ => Err(usage()),
    }
}

fn deploy(options: &TaskOptions) -> Result<(), String> {
    build_project(options, "production")?;
    verify_dist(&options.out_dir)?;
    println!(
        "Deploy build ready: upload `{}` to the static host.",
        options.out_dir.display()
    );
    Ok(())
}

fn run_dev(options: &TaskOptions) -> Result<(), String> {
    build_project(options, "dev")?;
    serve(options)
}

fn run_prod(options: &TaskOptions) -> Result<(), String> {
    build_project(options, "production")?;
    verify_dist(&options.out_dir)?;
    serve(options)
}

fn build_project(options: &TaskOptions, profile: &str) -> Result<(), String> {
    run_cargo_wexc([
        "build-project",
        "--config",
        path_str(&options.config_path)?,
        "--out",
        path_str(&options.out_dir)?,
        "--profile",
        profile,
    ])
}

fn verify_dist(out_dir: &Path) -> Result<(), String> {
    let project_report = out_dir.join("project-report.json");
    if project_report.is_file() {
        for report in project_route_reports(&project_report)? {
            let report_path = out_dir.join(report);
            run_cargo_wexc(["verify", path_str(&report_path)?])?;
            for output in route_output_files(&report_path)? {
                let artifact = out_dir.join(output.trim_start_matches('/'));
                if !artifact.is_file() {
                    return Err(format!(
                        "Deploy verification failed: required artifact `{}` is missing.",
                        artifact.display()
                    ));
                }
            }
        }
        return Ok(());
    }
    run_cargo_wexc(["verify", "--strict", path_str(out_dir)?])
}

fn serve(options: &TaskOptions) -> Result<(), String> {
    run_cargo_wexc([
        "serve",
        "--dir",
        path_str(&options.out_dir)?,
        "--host",
        &options.host,
        "--port",
        &options.port.to_string(),
    ])
}

fn run_cargo_wexc<'a>(args: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let mut command = Command::new("cargo");
    command.args(["run", "-p", "wexc", "--"]);
    command.args(args);
    let status = command
        .status()
        .map_err(|err| format!("Cannot run cargo wexc command: {err}"))?;
    require_success(status)
}

fn require_success(status: ExitStatus) -> Result<(), String> {
    if status.success() {
        Ok(())
    } else {
        Err(format!("Command failed with status {status}."))
    }
}

fn project_route_reports(project_report: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(project_report)
        .map_err(|err| format!("Cannot read `{}`: {err}", project_report.display()))?;
    let reports = extract_string_field_values(&text, "report");
    if reports.is_empty() {
        return Err(format!(
            "No route reports found in `{}`.",
            project_report.display()
        ));
    }
    Ok(reports)
}

fn route_output_files(report_path: &Path) -> Result<Vec<String>, String> {
    let text = fs::read_to_string(report_path)
        .map_err(|err| format!("Cannot read `{}`: {err}", report_path.display()))?;
    let mut outputs = Vec::new();
    for field in [
        "html",
        "css",
        "deferred_css",
        "wasm",
        "bindings",
        "patch_plan",
        "patch_buffer_compact",
        "wasm_loading_manifest",
        "runtime_adapter",
        "runtime_adapter_compact",
        "browser_host_adapter",
        "sitemap",
    ] {
        outputs.extend(
            extract_string_field_values(&text, field)
                .into_iter()
                .filter(|value| !value.is_empty()),
        );
    }
    if outputs.is_empty() {
        return Err(format!(
            "No route outputs found in `{}`.",
            report_path.display()
        ));
    }
    outputs.sort();
    outputs.dedup();
    Ok(outputs)
}

fn extract_string_field_values(text: &str, field: &str) -> Vec<String> {
    let needle = format!("\"{field}\":\"");
    let mut values = Vec::new();
    let mut offset = 0;
    while let Some(position) = text[offset..].find(&needle) {
        let start = offset + position + needle.len();
        let Some(value) = read_json_string_tail(&text[start..]) else {
            break;
        };
        offset = start + value.len() + 1;
        values.push(value);
    }
    values
}

fn read_json_string_tail(text: &str) -> Option<String> {
    let mut value = String::new();
    let mut escaped = false;
    for ch in text.chars() {
        if escaped {
            value.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' => escaped = true,
            '"' => return Some(value),
            _ => value.push(ch),
        }
    }
    None
}

#[derive(Debug)]
struct TaskOptions {
    config_path: PathBuf,
    out_dir: PathBuf,
    host: String,
    port: u16,
}

impl TaskOptions {
    fn parse(args: &[String]) -> Result<Self, String> {
        let mut config_path = None;
        let mut out_dir = PathBuf::from("dist");
        let mut host = "127.0.0.1".to_string();
        let mut port = 4173_u16;
        let mut index = 0;

        while index < args.len() {
            match args[index].as_str() {
                "--config" => {
                    let Some(value) = args.get(index + 1) else {
                        return Err(usage());
                    };
                    config_path = Some(PathBuf::from(value));
                    index += 2;
                }
                "--out" => {
                    let Some(value) = args.get(index + 1) else {
                        return Err(usage());
                    };
                    out_dir = PathBuf::from(value);
                    index += 2;
                }
                "--host" => {
                    let Some(value) = args.get(index + 1) else {
                        return Err(usage());
                    };
                    host = value.clone();
                    index += 2;
                }
                "--port" => {
                    let Some(value) = args.get(index + 1) else {
                        return Err(usage());
                    };
                    port = value
                        .parse::<u16>()
                        .map_err(|_| format!("Invalid --port value `{value}`."))?;
                    index += 2;
                }
                "--help" | "-h" => return Err(usage()),
                _ => return Err(usage()),
            }
        }

        Ok(Self {
            config_path: config_path.unwrap_or_else(default_config_path),
            out_dir,
            host,
            port,
        })
    }
}

fn default_config_path() -> PathBuf {
    for candidate in [
        "wex-project.json",
        "fixtures/wexboard-project.json",
        "fixtures/wex-project.json",
    ] {
        let path = PathBuf::from(candidate);
        if path.is_file() {
            return path;
        }
    }
    PathBuf::from("wex-project.json")
}

fn path_str(path: &Path) -> Result<&str, String> {
    path.to_str()
        .ok_or_else(|| format!("Path is not valid UTF-8: `{}`.", path.display()))
}

fn usage() -> String {
    "Usage:
  cargo deploy [--config <wex-project.json>] [--out <dist-dir>]
  cargo run-dev [--config <wex-project.json>] [--out <dist-dir>] [--host <host>] [--port <port>]
  cargo run-prod [--config <wex-project.json>] [--out <dist-dir>] [--host <host>] [--port <port>]"
        .to_string()
}
