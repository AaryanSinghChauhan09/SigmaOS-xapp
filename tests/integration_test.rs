// Integration test for SigmaOS-xapp
use sigmaos_xapp::AppDefaults;

#[test]
fn defaults_persist_across_instances_aaa() {
    // Arrange
    let mut d = AppDefaults::new();
    d.set("editor", "theme", "dark").unwrap();
    // Act — serialize and reload
    let text = d.to_json().unwrap();
    let back = AppDefaults::from_json(&text).unwrap();
    // Assert
    assert_eq!(back.get("editor", "theme"), Some("dark"));
}
