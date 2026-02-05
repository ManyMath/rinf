#[cfg(test)]
mod tests {
  use super::super::config::RinfConfig;
  use serde_yml;

  #[test]
  fn test_rinf_config_default() {
    let config = RinfConfig::default();
    assert_eq!(config.gen_input_crates, vec!["hub"]);
    assert_eq!(config.gen_output_dir, "lib/src/bindings");
  }

  #[test]
  fn test_rinf_config_deserialize_minimal() {
    let yaml = "{}";
    let config: RinfConfig = serde_yml::from_str(yaml).unwrap();
    assert_eq!(config.gen_input_crates, vec!["hub"]);
    assert_eq!(config.gen_output_dir, "lib/src/bindings");
  }

  #[test]
  fn test_rinf_config_backward_compatibility() {
    // Old config without web section should still work
    let yaml = r#"
gen_input_crates:
  - hub
gen_output_dir: lib/src/bindings
"#;
    let config: RinfConfig = serde_yml::from_str(yaml).unwrap();
    assert_eq!(config.gen_input_crates, vec!["hub"]);
    assert_eq!(config.gen_output_dir, "lib/src/bindings");
  }
}
