use anyhow::{Context, Result};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;

pub struct FlatpakBuilder {
    manifest_path: PathBuf,
    build_dir: PathBuf,
    repo_dir: PathBuf,
}

impl FlatpakBuilder {
    pub fn new(manifest_path: PathBuf) -> Result<Self> {
        let parent = manifest_path
            .parent()
            .context("Failed to get manifest parent directory")?;

        let build_dir = parent.join("build");
        let repo_dir = parent.join("repo");

        std::fs::create_dir_all(&build_dir)?;
        std::fs::create_dir_all(&repo_dir)?;

        Ok(Self {
            manifest_path,
            build_dir,
            repo_dir,
        })
    }

    /// Executes flatpak-builder and streams output via the provided sender
    pub fn build<F>(&self, mut on_output: F) -> Result<()>
    where
        F: FnMut(String) + Send + 'static,
    {
        // Check if flatpak-builder is installed
        on_output("Checking for flatpak-builder installation...\n".to_string());
        self.check_flatpak_builder_installed(&mut on_output)?;

        on_output("\nBuild Configuration:\n".to_string());
        on_output(format!("  • Manifest: {}\n", self.manifest_path.display()));
        on_output(format!("  • Build directory: {}\n", self.build_dir.display()));
        on_output(format!("  • Repository directory: {}\n\n", self.repo_dir.display()));

        let mut cmd = Command::new("flatpak-builder");
        cmd.arg("--force-clean")
            .arg("--repo")
            .arg(&self.repo_dir)
            .arg(&self.build_dir)
            .arg(&self.manifest_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        on_output("Executing flatpak-builder with --force-clean option...\n".to_string());
        on_output("This will download dependencies and compile the Flatpak package.\n\n".to_string());

        on_output("Build Output:\n".to_string());
        on_output("─────────────────────────────────────────────────────────\n".to_string());

        let mut child = cmd.spawn().context("Failed to spawn flatpak-builder")?;

        // Capture stdout and stderr
        let stdout = child.stdout.take().context("Failed to capture stdout")?;
        let stderr = child.stderr.take().context("Failed to capture stderr")?;

        // Create channel for receiving output from both streams
        let (tx, rx) = mpsc::channel::<String>();

        // Spawn thread to read stdout
        let tx_stdout = tx.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                match line {
                    Ok(line) => {
                        let _ = tx_stdout.send(format!("{}\n", line));
                    }
                    Err(e) => {
                        let _ = tx_stdout.send(format!("Error reading stdout: {}\n", e));
                        break;
                    }
                }
            }
        });

        // Spawn thread to read stderr
        let tx_stderr = tx.clone();
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            for line in reader.lines() {
                match line {
                    Ok(line) => {
                        let _ = tx_stderr.send(format!("{}\n", line));
                    }
                    Err(e) => {
                        let _ = tx_stderr.send(format!("Error reading stderr: {}\n", e));
                        break;
                    }
                }
            }
        });

        // Drop the original sender so the receiver knows when both threads are done
        drop(tx);

        // Read all output from both streams
        for msg in rx {
            on_output(msg);
        }

        on_output("\n─────────────────────────────────────────────────────────\n".to_string());
        on_output("Waiting for flatpak-builder to complete...\n".to_string());

        let status = child.wait().context("Failed to wait for child process")?;

        if status.success() {
            on_output("\n✓ flatpak-builder completed successfully!\n\n".to_string());
            on_output("Build Summary:\n".to_string());
            on_output(format!("  • Flatpak repository: {}\n", self.repo_dir.display()));
            on_output(format!("  • Build artifacts: {}\n\n", self.build_dir.display()));

            on_output("Next Steps - To install and run your Flatpak:\n\n".to_string());
            on_output("1. Add the local repository:\n".to_string());
            on_output(format!(
                "   flatpak --user remote-add --no-gpg-verify local-repo {}\n\n",
                self.repo_dir.display()
            ));
            on_output("2. Install the application:\n".to_string());
            on_output("   flatpak --user install local-repo <app-id>\n\n".to_string());
            on_output("3. Run the application:\n".to_string());
            on_output("   flatpak run <app-id>\n\n".to_string());
            on_output("(Replace <app-id> with your application ID)\n".to_string());
            Ok(())
        } else {
            let exit_code = status.code().unwrap_or(-1);
            let error_msg = format!(
                "flatpak-builder exited with error code: {}",
                exit_code
            );
            on_output(format!("\n✗ Build failed: {}\n", error_msg));
            on_output("\nCommon causes:\n".to_string());
            on_output("  • Missing runtime dependencies\n".to_string());
            on_output("  • Invalid manifest configuration\n".to_string());
            on_output("  • Network issues during dependency download\n".to_string());
            on_output("  • Insufficient disk space\n\n".to_string());
            on_output("Check the build output above for specific error messages.\n".to_string());
            anyhow::bail!(error_msg)
        }
    }

    fn check_flatpak_builder_installed<F>(&self, on_output: &mut F) -> Result<()>
    where
        F: FnMut(String),
    {
        let output = Command::new("which")
            .arg("flatpak-builder")
            .output()
            .context("Failed to check for flatpak-builder")?;

        if !output.status.success() {
            on_output("✗ ERROR: flatpak-builder is not installed!\n\n".to_string());
            on_output("To install flatpak-builder, run:\n".to_string());
            on_output("  sudo apt install flatpak-builder\n\n".to_string());
            on_output("Or use the install-deps.sh script in this project.\n".to_string());
            anyhow::bail!("flatpak-builder not found in PATH");
        }

        on_output("✓ flatpak-builder is installed and ready\n".to_string());
        Ok(())
    }
}
