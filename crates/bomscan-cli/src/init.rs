use std::io;
use std::path::Path;

use anyhow::{bail, Context, Result};
use bomscan_core::capfs::{self, Dir, WriteMode};

use crate::cli::{CiPlatform, InitArgs};

const GITHUB_WORKFLOW: &str = r#"name: bomscan SBOM Scan
on:
  push:
    branches: [master, main]
  pull_request:
jobs:
  bomscan:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Install bomscan
        run: cargo install --locked --git https://github.com/Pierre-Gronau-ndaal/shieldbom bomscan
      - name: Scan SBOM
        run: bomscan scan sbom.cdx.json --format sarif > bomscan.sarif
      - name: Upload SARIF
        uses: github/codeql-action/upload-sarif@v3
        with:
          sarif_file: bomscan.sarif
"#;

const GITLAB_SNIPPET: &str = r#"# Add this job to your .gitlab-ci.yml
bomscan:
  stage: test
  script:
    - cargo install --locked --git https://github.com/Pierre-Gronau-ndaal/shieldbom bomscan
    - bomscan scan sbom.cdx.json --format sarif > bomscan.sarif
  artifacts:
    reports:
      sast: bomscan.sarif
"#;

const BOMSCAN_TOML: &str = r#"# bomscan project configuration
# Docs: https://github.com/Pierre-Gronau-ndaal/shieldbom

[scan]
sbom_file = "sbom.cdx.json"
severity = "medium"

[output]
format = "table"
"#;

pub fn run(args: &InitArgs) -> Result<()> {
    // Trust boundary: `init` writes into the current directory and nowhere
    // else. Every write below goes through this capability.
    let here =
        capfs::open_ambient_dir(Path::new(".")).context("Failed to open the current directory")?;
    run_in_dir(args, &here, Path::new("."))
}

/// Write the files for `args` into `dir`. `shown` is the directory name used
/// in messages (`.` for the current directory).
pub fn run_in_dir(args: &InitArgs, dir: &Dir, shown: &Path) -> Result<()> {
    eprintln!("bomscan init");

    let mut created: Vec<String> = Vec::new();

    // Generate CI workflow file
    match args.ci {
        CiPlatform::Github => {
            let rel = Path::new(".github").join("workflows").join("bomscan.yml");
            write_file(dir, shown, &rel, GITHUB_WORKFLOW, args.force)?;
            created.push(shown.join(&rel).display().to_string());
        }
        CiPlatform::Gitlab => {
            let rel = Path::new("gitlab-bomscan.yml");
            write_file(dir, shown, rel, GITLAB_SNIPPET, args.force)?;
            created.push(shown.join(rel).display().to_string());
        }
        CiPlatform::None => {}
    }

    // Always generate bomscan.toml
    let rel = Path::new("bomscan.toml");
    write_file(dir, shown, rel, BOMSCAN_TOML, args.force)?;
    created.push(shown.join(rel).display().to_string());

    for file in &created {
        eprintln!("  Created: {file}");
    }

    eprintln!();
    eprintln!("Next steps:");
    eprintln!("  1. Generate your SBOM (e.g., cargo-sbom, syft, trivy)");
    eprintln!("  2. Run: bomscan scan sbom.cdx.json");
    eprintln!("  3. Commit and push to enable CI scanning");

    Ok(())
}

/// Write `content` to `rel` inside `dir`. Without `force`, an existing file is
/// an error and is left untouched; the existence check and the create are one
/// operation (`create_new`), so nothing can slip in between.
fn write_file(dir: &Dir, shown: &Path, rel: &Path, content: &str, force: bool) -> Result<()> {
    let display = shown.join(rel);
    if let Some(parent) = rel.parent() {
        if !parent.as_os_str().is_empty() {
            dir.create_dir_all(parent)
                .with_context(|| format!("Failed to create {}", shown.join(parent).display()))?;
        }
    }
    let mode = if force {
        WriteMode::Replace
    } else {
        WriteMode::CreateNew
    };
    match capfs::write_bytes(dir, rel, content.as_bytes(), mode) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => bail!(
            "{} already exists. Use --force to overwrite.",
            display.display()
        ),
        Err(e) => Err(e).with_context(|| format!("Failed to write {}", display.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::CiPlatform;

    fn make_args(ci: CiPlatform, force: bool) -> InitArgs {
        InitArgs {
            ci,
            force,
            yes: false,
        }
    }

    #[test]
    fn test_github_ci_creates_two_files() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();

        run_in_dir(&make_args(CiPlatform::Github, false), &dir, base).unwrap();

        assert!(base.join(".github/workflows/bomscan.yml").exists());
        assert!(base.join("bomscan.toml").exists());
    }

    #[test]
    fn test_force_false_existing_file_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();

        // Create file first
        run_in_dir(&make_args(CiPlatform::Github, false), &dir, base).unwrap();

        // Second run without --force should fail
        let result = run_in_dir(&make_args(CiPlatform::Github, false), &dir, base);
        assert!(result.is_err());
        let msg = result.unwrap_err().to_string();
        assert!(msg.contains("already exists"));
    }

    #[test]
    fn test_ci_none_creates_only_toml() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();

        run_in_dir(&make_args(CiPlatform::None, false), &dir, base).unwrap();

        assert!(base.join("bomscan.toml").exists());
        assert!(!base.join(".github").exists());
        assert!(!base.join("gitlab-bomscan.yml").exists());
    }

    #[test]
    fn test_force_overwrites_existing_file() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();

        run_in_dir(&make_args(CiPlatform::Github, false), &dir, base).unwrap();
        // Should not error with --force
        run_in_dir(&make_args(CiPlatform::Github, true), &dir, base).unwrap();
    }

    #[test]
    fn test_gitlab_ci_creates_correct_file() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();

        run_in_dir(&make_args(CiPlatform::Gitlab, false), &dir, base).unwrap();

        assert!(base.join("gitlab-bomscan.yml").exists());
        assert!(base.join("bomscan.toml").exists());
        assert!(!base.join(".github").exists());
    }

    #[test]
    fn test_without_force_existing_file_is_left_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();
        std::fs::write(base.join("bomscan.toml"), "mine").unwrap();

        let err = run_in_dir(&make_args(CiPlatform::None, false), &dir, base).unwrap_err();
        assert!(err.to_string().contains("bomscan.toml already exists"));
        assert_eq!(
            std::fs::read_to_string(base.join("bomscan.toml")).unwrap(),
            "mine"
        );
    }

    #[test]
    fn test_force_replaces_content() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();
        std::fs::write(base.join("bomscan.toml"), "x".repeat(4096)).unwrap();

        run_in_dir(&make_args(CiPlatform::None, true), &dir, base).unwrap();
        assert_eq!(
            std::fs::read_to_string(base.join("bomscan.toml")).unwrap(),
            BOMSCAN_TOML
        );
    }

    #[test]
    fn test_written_content_matches_the_templates() {
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path();
        let dir = capfs::open_ambient_dir(base).unwrap();
        run_in_dir(&make_args(CiPlatform::Github, false), &dir, base).unwrap();
        let read = |p: &str| std::fs::read_to_string(base.join(p)).unwrap();
        assert_eq!(read(".github/workflows/bomscan.yml"), GITHUB_WORKFLOW);
        assert_eq!(read("bomscan.toml"), BOMSCAN_TOML);
    }

    #[cfg(unix)]
    #[test]
    fn test_symlinked_github_dir_out_of_the_project_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        let elsewhere = tmp.path().join("elsewhere");
        std::fs::create_dir_all(&project).unwrap();
        std::fs::create_dir_all(&elsewhere).unwrap();
        std::os::unix::fs::symlink(&elsewhere, project.join(".github")).unwrap();
        let dir = capfs::open_ambient_dir(&project).unwrap();

        let err = run_in_dir(&make_args(CiPlatform::Github, false), &dir, &project).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("Failed to create"), "{msg}");
        assert!(!msg.contains("already exists"), "{msg}");
        assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn test_symlinked_toml_out_of_the_project_is_refused_even_with_force() {
        let tmp = tempfile::tempdir().unwrap();
        let project = tmp.path().join("project");
        std::fs::create_dir_all(&project).unwrap();
        let victim = tmp.path().join("victim");
        std::fs::write(&victim, "keep").unwrap();
        std::os::unix::fs::symlink(&victim, project.join("bomscan.toml")).unwrap();
        let dir = capfs::open_ambient_dir(&project).unwrap();

        let err = run_in_dir(&make_args(CiPlatform::None, true), &dir, &project).unwrap_err();
        let msg = format!("{err:#}");
        assert!(msg.contains("Failed to write"), "{msg}");
        assert!(!msg.contains("already exists"), "{msg}");
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "keep");
    }
}
