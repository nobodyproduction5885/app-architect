//! Integration proof of one local design-intent -> contract -> validation journey.
//! This does not imply CAD, native UI, or professional engineering acceptance.

use app_architect::ArchitectureContract;
use std::process::Command;
use uuid::Uuid;

#[test]
fn local_cli_contract_roundtrip() {
    let binary = env!("CARGO_BIN_EXE_app-architect");
    let input = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/design_intent.json");
    let path = std::env::temp_dir().join(format!(
        "app-architect-contract-test-{}.json",
        Uuid::new_v4()
    ));

    let export = Command::new(binary)
        .args(["export-contract", input])
        .arg(&path)
        .arg("1")
        .output()
        .expect("launch export command");
    assert!(
        export.status.success(),
        "export failed: {}",
        String::from_utf8_lossy(&export.stderr)
    );

    let bytes = std::fs::read(&path).expect("read emitted contract");
    let contract: ArchitectureContract =
        serde_json::from_slice(&bytes).expect("decode emitted contract");
    contract.validate().expect("schema and geometry consistent");
    assert_eq!(contract.schema_version, 1);
    assert_eq!(contract.rooms.len(), 4);
    assert_eq!(contract.rooms[0].name, "Workshop");
    assert_eq!(contract.rooms[0].program_space_id.as_deref(), Some("workshop"));
    assert_eq!(contract.rooms[1].program_space_id.as_deref(), Some("storage"));
    assert!(!contract.review.fabrication_ready);
    assert!(contract
        .warnings
        .iter()
        .any(|warning| warning.contains("not evaluated")));
    assert!(contract
        .warnings
        .iter()
        .any(|warning| warning.contains("area bounds")));

    let validate = Command::new(binary)
        .arg("validate-contract")
        .arg(&path)
        .output()
        .expect("launch validator");
    assert!(
        validate.status.success(),
        "validation failed: {}",
        String::from_utf8_lossy(&validate.stderr)
    );

    // Export is intentionally create-new; existing artifacts are never overwritten.
    let second_export = Command::new(binary)
        .args(["export-contract", input])
        .arg(&path)
        .arg("1")
        .output()
        .expect("launch repeat export");
    assert!(!second_export.status.success());

    std::fs::remove_file(path).expect("remove temp artifact");
}

#[test]
fn cli_rejects_invalid_variant_without_writing() {
    let binary = env!("CARGO_BIN_EXE_app-architect");
    let input = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/design_intent.json");
    let path = std::env::temp_dir().join(format!("app-architect-invalid-{}.json", Uuid::new_v4()));
    let output = Command::new(binary)
        .args(["export-contract", input])
        .arg(&path)
        .arg("9")
        .output()
        .expect("run CLI");
    assert!(!output.status.success());
    assert!(!path.exists());
}


#[test]
fn cli_compares_three_variants() {
    let binary = env!("CARGO_BIN_EXE_app-architect");
    let input = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/design_intent.json");
    let output = Command::new(binary)
        .args(["compare-concepts", input])
        .output()
        .expect("run comparator");
    assert!(
        output.status.success(),
        "compare failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("comparison JSON");
    let comparisons = value.as_array().expect("comparison list");
    assert_eq!(comparisons.len(), 3);
    for (index, comparison) in comparisons.iter().enumerate() {
        assert_eq!(comparison["variant_index"].as_u64(), Some(index as u64));
        assert_eq!(comparison["represented_floors"].as_u64(), Some(1));
        assert!(comparison["warnings"].is_array());
        let coverage = &comparison["constraint_coverage"];
        assert_eq!(coverage["report_kind"], "concept_constraint_coverage_v0_unapproved");
        assert_eq!(coverage["has_named_room_program"], true);
        assert_eq!(coverage["represented_floors"], 1);
        assert_eq!(coverage["requested_floors"], 1);
        assert_eq!(coverage["spaces"].as_array().map(Vec::len), Some(4));
        assert_eq!(coverage["spaces"][0]["floor_allocation_disposition"].as_str(), Some("unassessed"));
        assert!(coverage["nonapproval_notice"].as_str().unwrap().contains("not solved"));
    }
}


#[test]
fn legacy_brief_without_room_program_remains_accepted() {
    let binary = env!("CARGO_BIN_EXE_app-architect");
    let input = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/design_intent_legacy.json");
    let output_path = std::env::temp_dir()
        .join(format!("app-architect-legacy-{}.json", Uuid::new_v4()));
    let output = Command::new(binary)
        .args(["export-contract", input])
        .arg(&output_path)
        .arg("1")
        .output()
        .expect("run legacy export");
    assert!(
        output.status.success(),
        "legacy export failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let raw = std::fs::read(&output_path).expect("read legacy contract");
    let contract: ArchitectureContract = serde_json::from_slice(&raw).expect("decode");
    contract.validate().expect("validate old-shaped contract");
    assert!(contract.intent.room_program.is_none());
    assert!(contract.rooms.iter().all(|room| room.program_space_id.is_none()));
    std::fs::remove_file(output_path).expect("clean fixture output");
}
