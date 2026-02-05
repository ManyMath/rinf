#[cfg(test)]
mod tests {
  use super::super::entry::WebTarget;
  use serde_json;

  #[test]
  fn test_web_target_default() {
    assert_eq!(WebTarget::default(), WebTarget::Standard);
  }

  #[test]
  fn test_web_target_serialize_standard() {
    let target = WebTarget::Standard;
    let serialized = serde_json::to_string(&target).unwrap();
    assert_eq!(serialized, "\"standard\"");
  }

  #[test]
  fn test_web_target_serialize_extension() {
    let target = WebTarget::Extension;
    let serialized = serde_json::to_string(&target).unwrap();
    assert_eq!(serialized, "\"extension\"");
  }

  #[test]
  fn test_web_target_deserialize_standard() {
    let json = "\"standard\"";
    let target: WebTarget = serde_json::from_str(json).unwrap();
    assert_eq!(target, WebTarget::Standard);
  }

  #[test]
  fn test_web_target_deserialize_extension() {
    let json = "\"extension\"";
    let target: WebTarget = serde_json::from_str(json).unwrap();
    assert_eq!(target, WebTarget::Extension);
  }

  #[test]
  fn test_web_target_deserialize_invalid() {
    let json = "\"invalid\"";
    let result: Result<WebTarget, _> = serde_json::from_str(json);
    assert!(result.is_err());
  }
}
