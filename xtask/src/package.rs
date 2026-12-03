use std::{
    error::Error,
    fs::{self, File},
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{CheckError, cargo, repository_root};

const PACKAGE: &str = "matrix-workspace-shell";
const EXECUTABLE: &str = "matrix-workspace-client";
const DISPLAY_NAME: &str = "Matrix Workspace Client";
const BUNDLE_ID: &str = "com.jelsmadevelopment.matrix-workspace-client";

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    if args.next().is_some() {
        return Err("usage: cargo xtask package".into());
    }
    if !cfg!(target_os = "macos") {
        return Err("local macOS packaging requires a macOS host".into());
    }
    let repository = repository_root()?;
    let revision = output(
        "resolve package commit",
        Command::new("git")
            .args(["rev-parse", "--verify", "HEAD"])
            .current_dir(&repository),
    )?;
    let revision = revision.trim();
    let source = tempfile::tempdir()?;
    extract_source(&repository, revision, source.path())?;
    let target = host_target(source.path())?;
    let version = package_version(source.path())?;
    let candidate_root = repository.join("target/candidates");
    fs::create_dir_all(&candidate_root)?;
    let name = format!("{EXECUTABLE}-{version}-{}-{}", &revision[..12], target);
    let candidate = tempfile::Builder::new()
        .prefix(&format!("{name}-"))
        .tempdir_in(&candidate_root)?;
    let build = repository.join("target/candidate-build");
    let staging = tempfile::tempdir()?;
    let payload = staging.path().join(&name);
    fs::create_dir(&payload)?;

    run_command(
        "build macOS candidate",
        Command::new(cargo())
            .args([
                "build",
                "--locked",
                "--release",
                "-p",
                PACKAGE,
                "--target",
                &target,
            ])
            .current_dir(source.path())
            .env("CARGO_TARGET_DIR", &build),
    )?;
    let binary = build.join(&target).join("release").join(EXECUTABLE);
    assemble_mac_bundle(&payload, &binary, &version)?;
    fs::copy(source.path().join("LICENSE"), payload.join("LICENSE"))?;
    fs::copy(
        source
            .path()
            .join("crates/shell/assets/fonts/LICENSE-NOTO-CJK"),
        payload.join("LICENSE-NOTO-CJK"),
    )?;
    let metadata = json!({
        "name": DISPLAY_NAME,
        "version": version,
        "commit": revision,
        "target": target,
        "profile": "release",
        "signature": "ad-hoc",
    });
    fs::write(
        payload.join("candidate.json"),
        serde_json::to_string_pretty(&metadata)? + "\n",
    )?;

    let archive_name = format!("{name}.tar.gz");
    let archive = candidate.path().join(&archive_name);
    run_command(
        "archive candidate",
        Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(staging.path())
            .arg(&name),
    )?;
    let checksum = checksum(&archive)?;
    fs::write(
        candidate.path().join("SHA256SUMS"),
        format!("{checksum}  {archive_name}\n"),
    )?;
    println!("{}", candidate.keep().join(archive_name).display());
    Ok(())
}

fn host_target(source: &Path) -> Result<String, Box<dyn Error>> {
    let rustc = output(
        "query Rust host target",
        Command::new("rustc").arg("-vV").current_dir(source),
    )?;
    rustc
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(ToOwned::to_owned)
        .ok_or_else(|| "Rust host target not found".into())
}

fn extract_source(repository: &Path, revision: &str, source: &Path) -> Result<(), Box<dyn Error>> {
    let mut archive = Command::new("git")
        .args(["archive", "--format=tar", revision])
        .current_dir(repository)
        .stdout(Stdio::piped())
        .spawn()?;
    let stream = archive
        .stdout
        .take()
        .ok_or("source archive has no output stream")?;
    let extracted = run_command(
        "extract committed package source",
        Command::new("tar")
            .args(["-xf", "-", "-C"])
            .arg(source)
            .stdin(stream),
    );
    let status = archive.wait()?;
    if !status.success() {
        return Err(CheckError::new("archive committed package source", status).into());
    }
    extracted
}

fn package_version(source: &Path) -> Result<String, Box<dyn Error>> {
    let metadata = output(
        "read committed package metadata",
        Command::new(cargo())
            .args(["metadata", "--no-deps", "--locked", "--format-version", "1"])
            .current_dir(source),
    )?;
    let metadata: Value = serde_json::from_str(&metadata)?;
    metadata["packages"]
        .as_array()
        .and_then(|packages| {
            packages
                .iter()
                .find(|package| package["name"] == PACKAGE)?
                .get("version")?
                .as_str()
        })
        .map(ToOwned::to_owned)
        .ok_or_else(|| "workspace client version not found".into())
}

fn assemble_mac_bundle(payload: &Path, binary: &Path, version: &str) -> Result<(), Box<dyn Error>> {
    let bundle = payload.join(format!("{DISPLAY_NAME}.app"));
    let contents = bundle.join("Contents");
    fs::create_dir_all(contents.join("MacOS"))?;
    fs::copy(binary, contents.join("MacOS").join(EXECUTABLE))?;
    fs::write(
        contents.join("Info.plist"),
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleExecutable</key><string>{EXECUTABLE}</string>
  <key>CFBundleIdentifier</key><string>{BUNDLE_ID}</string>
  <key>CFBundleName</key><string>{DISPLAY_NAME}</string>
  <key>CFBundleDisplayName</key><string>{DISPLAY_NAME}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundleVersion</key><string>{version}</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
"#
        ),
    )?;
    run_command(
        "sign local macOS bundle",
        Command::new("codesign")
            .args(["--force", "--sign", "-"])
            .arg(&bundle),
    )?;
    run_command(
        "verify local macOS bundle",
        Command::new("codesign")
            .args(["--verify", "--strict"])
            .arg(bundle),
    )
}

fn checksum(archive: &Path) -> Result<String, Box<dyn Error>> {
    let mut file = File::open(archive)?;
    let mut sha = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let length = file.read(&mut buffer)?;
        if length == 0 {
            return Ok(hex::encode(sha.finalize()));
        }
        sha.update(&buffer[..length]);
    }
}

fn run_command(label: &str, command: &mut Command) -> Result<(), Box<dyn Error>> {
    println!("running {label}");
    let status = command.status()?;
    if !status.success() {
        return Err(CheckError::new(label, status).into());
    }
    Ok(())
}

fn output(label: &str, command: &mut Command) -> Result<String, Box<dyn Error>> {
    let output = command.stderr(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err(CheckError::new(label, output.status).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}
