use crate::dimmedln;
use crate::tool::{
  SetupError, apply_rust_template, build_webassembly,
  check_internet_connection, generate_dart_code, load_verified_rinf_config,
  provide_server_command, read_publish_to, watch_and_generate_dart_code,
};
use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::env::current_dir;
use std::path::Path;

/// Target platform for web builds
#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum WebTarget {
  /// Standard web application (default)
  #[value(name = "standard")]
  Standard,

  /// Browser extension (Manifest V3 compatible)
  #[value(name = "extension")]
  Extension,
}

impl Default for WebTarget {
  fn default() -> Self {
    WebTarget::Standard
  }
}

impl std::fmt::Display for WebTarget {
  fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    match self {
      WebTarget::Standard => write!(f, "standard"),
      WebTarget::Extension => write!(f, "extension"),
    }
  }
}

#[derive(Parser)]
#[command(about = "CLI tool for building apps using Rust in Flutter")]
struct CliInput {
  #[command(subcommand)]
  command: CliCommand,
}

#[derive(Subcommand)]
enum CliCommand {
  /// Show Rinf configuration resolved from `pubspec.yaml`
  Config,
  /// Apply Rust template to the current Flutter project
  Template,
  /// Generate Dart code from Rust structs with attributes
  Gen {
    /// Continuously watch Rust files
    #[arg(short, long)]
    watch: bool,
  },
  /// Build the WebAssembly module for the web
  Wasm {
    /// Build in release mode
    #[arg(short, long)]
    release: bool,

    /// Target platform for web build (standard or extension)
    #[arg(long, value_enum, default_value = "standard")]
    target: WebTarget,
  },
  /// Get full `flutter run` command with web headers
  Server {
    /// Include the release mode argument
    #[arg(short, long)]
    release: bool,
  },
}

pub fn run_command() -> Result<(), SetupError> {
  // Check the internet connection status and remember it.
  let is_internet_connected = check_internet_connection();

  // Check if the current directory is Flutter app's root.
  let root_dir = current_dir()?;
  if !is_flutter_app_project(&root_dir) {
    return Err(SetupError::NotFlutterApp);
  }

  // Run a command from user input.
  let cli = CliInput::parse();
  match cli.command {
    CliCommand::Config => {
      let rinf_config = load_verified_rinf_config(&root_dir)?;
      dimmedln!("{}", rinf_config);
    }
    CliCommand::Template => {
      let rinf_config = load_verified_rinf_config(&root_dir)?;
      apply_rust_template(&root_dir, &rinf_config)?;
      println!("Rust template is now ready 🎉");
    }
    CliCommand::Gen { watch } => {
      let rinf_config = load_verified_rinf_config(&root_dir)?;
      if watch {
        watch_and_generate_dart_code(&root_dir, &rinf_config)?;
      } else {
        generate_dart_code(&root_dir, &rinf_config)?;
        println!("Dart signal classes were generated successfully 🎉");
      }
    }
    CliCommand::Wasm { release, target } => {
      build_webassembly(&root_dir, release, target, is_internet_connected)?;
      dimmedln!("To get the Flutter web server command, run `rinf server`");
      println!("The WebAssembly module has been built to `web/pkg` 🎉");
    }
    CliCommand::Server { release } => {
      provide_server_command(release)?;
      let full_guide = concat!(
        "Full `flutter run` command for the web",
        " has been copied to the clipboard"
      );
      dimmedln!("{}", full_guide);
    }
  }

  Ok(())
}

fn is_flutter_app_project(root_dir: &Path) -> bool {
  let spec_file = root_dir.join("pubspec.yaml");
  let publish_to = match read_publish_to(&spec_file) {
    Some(inner) => inner,
    // If the field is not readable,
    // just treat this directory as a Flutter app project.
    None => return true,
  };
  publish_to == "none"
}
