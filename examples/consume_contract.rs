//! Demonstration of consuming a conceptual handoff without depending on app-architect.
//! The future CAD/assembly consumer should add its own domain validation.

use serde_json::Value;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("Usage: cargo run --example consume_contract -- <contract.json>")?;
    let document: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    if document.get("schema_version").and_then(Value::as_u64) != Some(1)
        || document.get("kind").and_then(Value::as_str) != Some("concept_proposal")
        || document.get("approval_state").and_then(Value::as_str) != Some("proposal_only")
        || document.pointer("/proposal/geometry_unit").and_then(Value::as_str) != Some("mm")
        || document.pointer("/review/fabrication_ready").and_then(Value::as_bool) != Some(false)
    {
        return Err("Unsupported, unreviewed, or misrepresented concept contract".into());
    }
    let rooms = document
        .get("rooms")
        .and_then(Value::as_array)
        .ok_or("Missing room array")?;
    if rooms.is_empty() {
        return Err("Concept contains no rooms".into());
    }
    let overlaps = document
        .pointer("/review/room_overlap_pairs")
        .and_then(Value::as_array)
        .ok_or("Missing overlap assessment")?;
    if !overlaps.is_empty() {
        return Err("Proposed rooms overlap; revise before CAD import".into());
    }
    for room in rooms {
        for key in ["x_mm", "y_mm", "width_mm", "height_mm"] {
            let value = room.get(key).and_then(Value::as_f64).ok_or("Missing room dimension")?;
            if !value.is_finite() {
                return Err("Non-finite room dimension".into());
            }
            if (key == "width_mm" || key == "height_mm") && value <= 0.0 {
                return Err("Room dimension must be positive".into());
            }
        }
    }
    println!(
        "Consumer parsed {} proposed room footprints in millimeters; review before CAD conversion.",
        rooms.len()
    );
    Ok(())
}
