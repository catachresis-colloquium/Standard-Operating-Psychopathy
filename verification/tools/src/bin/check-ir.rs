use ijson_jcs::to_jcs;
use serde_json::{Value, json};
use sop_verification::{Result, read_json};
use std::{io::Write, path::Path, process::Command};

fn expect(name: &str, doc: &Value, code: i32, verdict: &str) -> Result<()> {
    let mut file = tempfile::NamedTempFile::new()?;
    file.write_all(&to_jcs(doc)?)?;
    let checker = std::env::current_exe()?.with_file_name("tropecheck-rs");
    let result = Command::new("timeout")
        .arg("10")
        .arg(checker)
        .arg(file.path())
        .output()?;
    let actual = std::str::from_utf8(&result.stdout)?.trim();
    if result.status.code() != Some(code) || actual != verdict {
        return Err(format!(
            "{name}: expected {code} {verdict}, got {} {actual}",
            result.status
        )
        .into());
    }
    println!("{name}: {actual}");
    Ok(())
}
fn main() -> Result<()> {
    let note =
        read_json(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../pantry/key-note.ir.json"))?;
    expect("search from hint", &note, 0, "p-sufficient")?;
    let mut archive = note.clone();
    archive["use_model"]["output"] = json!("sighting");
    expect("search from archive", &archive, 0, "p-sufficient")?;
    let mut attribution = note.clone();
    let floor = &mut attribution["use_model"]["floor"];
    for coord in floor["fate"]
        .as_object_mut()
        .ok_or("floor.fate")?
        .values_mut()
    {
        coord["k"] = json!("Present");
    }
    floor["bond"]["k"] = json!("Intact");
    expect(
        "attribute from hint",
        &attribution,
        1,
        "p-insufficient\twitness=pin-note\tcoord=fate.bearer",
    )?;
    let mut bad = note;
    bad["edges"][0]["grade"]["bond"]["k"] = json!("Misbound");
    expect(
        "invalid grade",
        &bad,
        2,
        "validation-fault\tedges/pin-note/grade/bond: deceptive Misbound is not writable (prevent profile)",
    )
}
