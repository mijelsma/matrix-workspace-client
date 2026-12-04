use std::{
    error::Error,
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use serde_json::Value;
use sha2::{Digest as _, Sha256};

use super::{CheckError, cargo};

pub(super) const PACKAGE: &str = "matrix-workspace-shell";
pub(super) const EXECUTABLE: &str = "matrix-workspace-client";
pub(super) const DISPLAY_NAME: &str = "Summit";

pub(super) fn committed_revision(repository: &Path) -> Result<String, Box<dyn Error>> {
    let revision = output(
        "resolve package commit",
        Command::new("git")
            .args(["rev-parse", "--verify", "HEAD"])
            .current_dir(repository),
    )?;
    Ok(revision.trim().to_owned())
}

pub(super) fn extract_source(
    repository: &Path,
    revision: &str,
    source: &Path,
) -> Result<(), Box<dyn Error>> {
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

pub(super) fn package_version(source: &Path) -> Result<String, Box<dyn Error>> {
    let metadata = output(
        "read package metadata",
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

pub(super) fn host_target(source: &Path) -> Result<String, Box<dyn Error>> {
    let rustc = output(
        "query Rust host target",
        Command::new("rustc")
            .arg("-vV")
            .current_dir(source)
            .env_remove("RUSTUP_TOOLCHAIN"),
    )?;
    rustc
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .map(ToOwned::to_owned)
        .ok_or_else(|| "Rust host target not found".into())
}

pub(super) fn build_release_executable(
    source: &Path,
    build: &Path,
    target: &str,
    executable: &str,
    destination: &Path,
) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(build)?;
    let package_lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(build.join(".package.lock"))?;
    // Cargo releases its lock before staging. Keep other candidate builders
    // out until the executable has been copied for this source revision.
    package_lock.lock()?;
    run_command(
        "build native candidate",
        // Resolve the toolchain from the committed snapshot rather than from
        // an override that was used to start xtask in the working tree.
        Command::new("cargo")
            .args([
                "build",
                "--locked",
                "--release",
                "-p",
                PACKAGE,
                "--bin",
                EXECUTABLE,
                "--target",
                target,
            ])
            .current_dir(source)
            .env_remove("RUSTUP_TOOLCHAIN")
            .env("CARGO_TARGET_DIR", build),
    )?;
    let binary = build.join(target).join("release").join(executable);
    fs::create_dir_all(destination)?;
    fs::copy(binary, destination.join(executable))?;
    Ok(())
}

pub(super) fn copy_licenses(source: &Path, payload: &Path) -> Result<(), Box<dyn Error>> {
    fs::copy(source.join("LICENSE"), payload.join("LICENSE"))?;
    fs::copy(
        source.join("crates/shell/assets/fonts/LICENSE-NOTO-CJK"),
        payload.join("LICENSE-NOTO-CJK"),
    )?;
    Ok(())
}

pub(super) fn write_archive(
    candidate_root: &Path,
    name: &str,
    directory: &Path,
    entry: &str,
) -> Result<PathBuf, Box<dyn Error>> {
    fs::create_dir_all(candidate_root)?;
    let candidate = tempfile::Builder::new()
        .prefix(&format!("{name}-"))
        .tempdir_in(candidate_root)?;
    let archive_name = format!("{name}.tar.gz");
    let archive = candidate.path().join(&archive_name);
    run_command(
        "archive candidate",
        Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(directory)
            .arg(entry),
    )?;
    let checksum = checksum(&archive)?;
    fs::write(
        candidate.path().join("SHA256SUMS"),
        format!("{checksum}  {archive_name}\n"),
    )?;
    Ok(candidate.keep().join(archive_name))
}

pub(super) fn checksum(archive: &Path) -> Result<String, Box<dyn Error>> {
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

pub(super) fn run_command(label: &str, command: &mut Command) -> Result<(), Box<dyn Error>> {
    println!("running {label}");
    let status = command.status()?;
    if !status.success() {
        return Err(CheckError::new(label, status).into());
    }
    Ok(())
}

pub(super) fn output(label: &str, command: &mut Command) -> Result<String, Box<dyn Error>> {
    let output = command.stderr(Stdio::inherit()).output()?;
    if !output.status.success() {
        return Err(CheckError::new(label, output.status).into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archive_contains_the_chosen_payload_and_has_a_sha256_sidecar() {
        let temporary = tempfile::tempdir().unwrap();
        let staging = temporary.path().join("staging");
        fs::create_dir(&staging).unwrap();
        fs::write(staging.join("index.html"), "fixture").unwrap();
        let archive =
            write_archive(&temporary.path().join("out"), "candidate", &staging, ".").unwrap();
        let entries = output(
            "inspect fixture archive",
            Command::new("tar").arg("-tzf").arg(&archive),
        )
        .unwrap();
        assert!(entries.lines().any(|entry| entry == "./index.html"));
        assert!(!entries.contains("staging"));
        assert_eq!(
            fs::read_to_string(archive.with_file_name("SHA256SUMS")).unwrap(),
            format!("{}  candidate.tar.gz\n", checksum(&archive).unwrap())
        );
    }
}
