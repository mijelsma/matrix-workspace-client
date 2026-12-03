use std::{
    error::Error,
    fs::{self, File},
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::{
    CheckError, cargo,
    mac_icon::{MAC_ICON_NAME, write_mac_icon},
    mac_release_configuration::MacReleaseConfiguration,
    repository_root,
};

pub(super) const PACKAGE: &str = "matrix-workspace-shell";
pub(super) const EXECUTABLE: &str = "matrix-workspace-client";
pub(super) const DISPLAY_NAME: &str = "Summit";
const BUNDLE_ID: &str = "com.jelsmadevelopment.matrix-workspace-client";
const SPARKLE_SHA256: &str = "c2bf58aa8387266ac179357b1415d6f2635f044da8be41042af32425dae6da0c";
const PACKAGE_USAGE: &str = "usage: cargo xtask package [--release-config <file>]";

pub(super) enum MacBundleSigning<'a> {
    AdHoc,
    Development(&'a str),
    Release(&'a MacReleaseConfiguration),
}

pub(super) fn run(mut args: impl Iterator<Item = String>) -> Result<(), Box<dyn Error>> {
    let release = match (args.next().as_deref(), args.next(), args.next()) {
        (None, None, None) => None,
        (Some("--release-config"), Some(path), None) => {
            Some(MacReleaseConfiguration::read(Path::new(&path))?)
        }
        _ => return Err(PACKAGE_USAGE.into()),
    };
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
    let bundle = payload.join(format!("{DISPLAY_NAME}.app"));
    build_mac_executable(source.path(), &build, &target, &bundle)?;
    let signing = release
        .as_ref()
        .map_or(MacBundleSigning::AdHoc, MacBundleSigning::Release);
    assemble_mac_bundle(source.path(), &bundle, &version, signing)?;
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
        "signature": if release.is_some() { "developer-id" } else { "ad-hoc" },
        "channel": release.as_ref().map(MacReleaseConfiguration::channel),
        "build_number": release.as_ref().map(|config| config.build_number),
    });
    fs::write(
        payload.join("candidate.json"),
        serde_json::to_string_pretty(&metadata)? + "\n",
    )?;

    let archive_name = format!("{name}.tar.gz");
    let archive = candidate.path().join(&archive_name);
    // Sparkle expects the updated app at the archive root.
    let (archive_directory, archive_entry) = if release.is_some() {
        (payload.as_path(), ".")
    } else {
        (staging.path(), name.as_str())
    };
    run_command(
        "archive candidate",
        Command::new("tar")
            .arg("-czf")
            .arg(&archive)
            .arg("-C")
            .arg(archive_directory)
            .arg(archive_entry),
    )?;
    let checksum = checksum(&archive)?;
    fs::write(
        candidate.path().join("SHA256SUMS"),
        format!("{checksum}  {archive_name}\n"),
    )?;
    println!("{}", candidate.keep().join(archive_name).display());
    Ok(())
}

fn build_mac_executable(
    source: &Path,
    build: &Path,
    target: &str,
    bundle: &Path,
) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(build)?;
    let package_lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(build.join(".package.lock"))?;
    // Cargo releases its build lock before we copy the shared executable. Hold
    // our lock until this candidate owns a copy of the binary for its revision.
    package_lock.lock()?;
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
                target,
            ])
            .current_dir(source)
            .env("CARGO_TARGET_DIR", build),
    )?;
    let executable = build.join(target).join("release").join(EXECUTABLE);
    let macos = bundle.join("Contents/MacOS");
    fs::create_dir_all(&macos)?;
    fs::copy(executable, macos.join(EXECUTABLE))?;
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

pub(super) fn assemble_mac_bundle(
    source: &Path,
    bundle: &Path,
    version: &str,
    signing: MacBundleSigning<'_>,
) -> Result<(), Box<dyn Error>> {
    let contents = bundle.join("Contents");
    write_mac_icon(&source.join("web/summit.svg"), &contents)?;
    let mut info = json!({
        "CFBundleExecutable": EXECUTABLE,
        "CFBundleIdentifier": BUNDLE_ID,
        "CFBundleName": DISPLAY_NAME,
        "CFBundleDisplayName": DISPLAY_NAME,
        "CFBundleIconFile": MAC_ICON_NAME,
        "CFBundlePackageType": "APPL",
        "CFBundleShortVersionString": version.split(['-', '+']).next().unwrap_or(version),
        "CFBundleVersion": version,
        "NSHighResolutionCapable": true,
    });
    if let MacBundleSigning::Release(release) = &signing {
        info["CFBundleVersion"] = json!(release.build_number.to_string());
        info["SUFeedURL"] = json!(release.update_feed);
        info["SUPublicEDKey"] = json!(release.update_public_key);
        info["SURequireSignedFeed"] = json!(true);
        info["SUVerifyUpdateBeforeExtraction"] = json!(true);
        info["SUEnableAutomaticChecks"] = json!(true);
        info["SUAllowsAutomaticUpdates"] = json!(false);
        info["SUAutomaticallyUpdate"] = json!(false);
    }
    let plist = contents.join("Info.plist");
    fs::write(&plist, serde_json::to_vec(&info)?)?;
    run_command(
        "write the bundle property list",
        Command::new("plutil").args(["-convert", "xml1"]).arg(plist),
    )?;
    match signing {
        MacBundleSigning::Release(release) => {
            embed_sparkle(&contents, release)?;
            sign_for_distribution(bundle, &release.developer_id)?;
        }
        MacBundleSigning::Development(identity) => run_command(
            "sign macOS development bundle",
            Command::new("codesign")
                .args(["--force", "--timestamp=none", "--sign", identity])
                .arg(bundle),
        )?,
        MacBundleSigning::AdHoc => run_command(
            "sign local macOS bundle",
            Command::new("codesign")
                .args(["--force", "--sign", "-"])
                .arg(bundle),
        )?,
    }
    run_command(
        "verify macOS bundle and embedded code",
        Command::new("codesign")
            .args(["--verify", "--strict", "--deep"])
            .arg(bundle),
    )
}

fn embed_sparkle(contents: &Path, release: &MacReleaseConfiguration) -> Result<(), Box<dyn Error>> {
    if checksum(&release.sparkle_archive)? != SPARKLE_SHA256 {
        return Err("the Sparkle archive does not match the pinned 2.10.0 release".into());
    }
    let unpacked = tempfile::tempdir()?;
    run_command(
        "extract the verified Sparkle release",
        Command::new("tar")
            .arg("-xf")
            .arg(&release.sparkle_archive)
            .arg("-C")
            .arg(unpacked.path()),
    )?;
    let resources = contents.join("Resources");
    fs::create_dir(&resources)?;
    fs::copy(
        unpacked.path().join("LICENSE"),
        resources.join("LICENSE-SPARKLE"),
    )?;
    let frameworks = contents.join("Frameworks");
    fs::create_dir(&frameworks)?;
    let framework = frameworks.join("Sparkle.framework");
    run_command(
        "embed Sparkle.framework",
        Command::new("ditto")
            .arg(unpacked.path().join("Sparkle.framework"))
            .arg(&framework),
    )?;
    let version = framework.join("Versions/B");
    sign_for_distribution(&version.join("Autoupdate"), &release.developer_id)?;
    sign_for_distribution(&version.join("Updater.app"), &release.developer_id)?;
    let services = version.join("XPCServices");
    if services.is_dir() {
        for entry in fs::read_dir(services)? {
            let bundle = entry?.path();
            if bundle.extension().is_some_and(|ext| ext == "xpc") {
                sign_for_distribution(&bundle, &release.developer_id)?;
            }
        }
    }
    sign_for_distribution(&framework, &release.developer_id)
}

fn sign_for_distribution(path: &Path, identity: &str) -> Result<(), Box<dyn Error>> {
    run_command(
        "sign macOS distribution code",
        Command::new("codesign")
            .args([
                "--force",
                "--timestamp",
                "--preserve-metadata=entitlements",
                "--options",
                "runtime",
                "--sign",
                identity,
            ])
            .arg(path),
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

pub(super) fn run_command(label: &str, command: &mut Command) -> Result<(), Box<dyn Error>> {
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
