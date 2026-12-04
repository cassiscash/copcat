//! Reports the git tag as the crate version, since `Cargo.toml` deliberately has
//! no version: releases are cut by tagging, and `--version` should say which tag
//! a build came from.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=.git/HEAD");
    println!("cargo:rerun-if-changed=.git/refs/tags");
    println!("cargo:rerun-if-changed=.git/packed-refs");
    println!("cargo:rerun-if-env-changed=GITHUB_REF_NAME");

    let version = git_version()
        .or_else(github_ref_version)
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").into());
    println!("cargo:rustc-env=COPCAT_VERSION={version}");
}

/// `git describe --tags --always --dirty`, without the leading `v` of the tag.
fn git_version() -> Option<String> {
    let output = Command::new("git")
        .args(["describe", "--tags", "--always", "--dirty"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let version = String::from_utf8(output.stdout).ok()?;
    Some(trim_tag(version.trim()))
}

/// CI checkouts may lack the tag in the object database; the ref name has it.
fn github_ref_version() -> Option<String> {
    let reference = std::env::var("GITHUB_REF_NAME").ok()?;
    reference.starts_with('v').then(|| trim_tag(&reference))
}

fn trim_tag(version: &str) -> String {
    version.strip_prefix('v').unwrap_or(version).to_string()
}
