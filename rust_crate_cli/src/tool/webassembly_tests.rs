#[cfg(test)]
mod tests {
  use super::super::webassembly::generate_external_loader;
  use std::fs;
  use tempfile;

  #[test]
  fn test_generate_external_loader_creates_file() {
    let temp_dir = tempfile::tempdir().unwrap();
    let out_path = temp_dir.path().to_path_buf();

    generate_external_loader(&out_path, "hub").unwrap();

    let loader_path = out_path.join("hub_loader.js");
    assert!(loader_path.exists());
  }

  #[test]
  fn test_generate_external_loader_correct_filename() {
    let temp_dir = tempfile::tempdir().unwrap();
    let out_path = temp_dir.path().to_path_buf();

    generate_external_loader(&out_path, "custom_module").unwrap();

    let loader_path = out_path.join("custom_module_loader.js");
    assert!(loader_path.exists());
  }

  #[test]
  fn test_generate_external_loader_no_template_variables() {
    let temp_dir = tempfile::tempdir().unwrap();
    let out_path = temp_dir.path().to_path_buf();

    generate_external_loader(&out_path, "hub").unwrap();

    let loader_path = out_path.join("hub_loader.js");
    let content = fs::read_to_string(&loader_path).unwrap();

    assert!(!content.contains("{{VERSION}}"));
    assert!(!content.contains("{{MODULE_NAME}}"));
  }

  #[test]
  fn test_generate_external_loader_content_structure() {
    let temp_dir = tempfile::tempdir().unwrap();
    let out_path = temp_dir.path().to_path_buf();

    generate_external_loader(&out_path, "hub").unwrap();

    let loader_path = out_path.join("hub_loader.js");
    let content = fs::read_to_string(&loader_path).unwrap();

    assert!(content.contains("import.meta.url"));
    assert!(content.contains("await import("));
    assert!(content.contains("globalThis.wasmBindings"));
    assert!(content.contains("completeRinfLoad"));
  }

  #[test]
  fn test_generate_external_loader_valid_javascript() {
    let temp_dir = tempfile::tempdir().unwrap();
    let out_path = temp_dir.path().to_path_buf();

    generate_external_loader(&out_path, "hub").unwrap();

    let loader_path = out_path.join("hub_loader.js");
    let content = fs::read_to_string(&loader_path).unwrap();

    assert!(content.contains("async"));
    assert!(content.contains("try"));
    assert!(content.contains("catch"));
    assert!(content.contains("'use strict'"));
  }

  #[test]
  fn test_generate_external_loader_nonexistent_directory() {
    let temp_dir = tempfile::tempdir().unwrap();
    let nonexistent = temp_dir.path().join("nonexistent");

    let result = generate_external_loader(&nonexistent, "hub");
    assert!(result.is_err());
  }
}
