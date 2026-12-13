use sop_verification::{Result, Schema};
use std::{fs, io::Read, path::Path};

fn main() -> Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let schema = Schema::load(&root.join("verification/seat-frame.schema.json"))?;
    let expected = fs::read(root.join("crates/sop-ward/examples/dennis-recording.frames.jsonl"))?;
    let mut actual = Vec::new();
    std::io::stdin()
        .take(expected.len() as u64 + 1)
        .read_to_end(&mut actual)?;
    if actual != expected {
        return Err("Rust export differs from the checked-in seat recording".into());
    }
    let mut count = 0;
    for line in std::str::from_utf8(&actual)?.lines() {
        let frame = ijson_jcs::parse_json(line, ijson_jcs::JsonMode::Strict)?;
        if ijson_jcs::to_jcs(&frame)? != line.as_bytes() {
            return Err(format!("frame {} is not canonical JCS", count + 1).into());
        }
        schema.validate(&frame)?;
        if ["tick", "journal", "roots"]
            .iter()
            .any(|key| frame.get(key).is_some())
        {
            return Err("host-only provenance in a seat recording".into());
        }
        count += 1;
    }
    if count == 0 {
        return Err("empty seat recording".into());
    }
    println!("seat-frame/1: {count} generated, byte-matched and schema-valid records");
    Ok(())
}
