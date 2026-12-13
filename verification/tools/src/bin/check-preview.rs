use ijson_jcs::to_jcs;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sop_verification::{Result, Schema, read_json};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

fn run(command: &mut Command, input: &[u8]) -> Result<Output> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    child.stdin.take().ok_or("no stdin")?.write_all(input)?;
    Ok(child.wait_with_output()?)
}
fn checked(out: Output) -> Result<Vec<u8>> {
    if !out.status.success() {
        return Err(format!("{} {}", out.status, String::from_utf8_lossy(&out.stderr)).into());
    }
    Ok(out.stdout)
}
fn produce(input: &[u8], valid: bool) -> Result<Vec<u8>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("ward.json");
    let runner = std::env::current_exe()?.with_file_name("ward-preview");
    let out = run(
        Command::new("timeout")
            .arg("10")
            .arg(runner)
            .arg("--emit-epistemic")
            .arg(&path),
        input,
    )?;
    if !valid {
        assert_eq!(out.status.code(), Some(1));
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("Ward preview failed:") && !path.exists()
        );
        return Ok(Vec::new());
    }
    checked(out)?;
    Ok(fs::read(path)?)
}
fn chain(
    studio: &Path,
    validator: &Path,
    response: &Schema,
    policies: &Path,
    doc: &Value,
    data: &[u8],
) -> Result<()> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("request.json");
    fs::write(&path, to_jcs(doc)?)?;
    let runner = std::env::current_exe()?.with_file_name("ward-preview");
    let mut cmd = Command::new("timeout");
    cmd.arg("30")
        .arg(studio)
        .args(["preview", "--runner"])
        .arg(runner)
        .arg("--validator")
        .arg(validator)
        .arg("--policies")
        .arg(policies)
        .args([
            "--runner-output-flag=--emit-epistemic",
            "--runner-arg=--request",
        ])
        .arg(format!("--runner-arg={}", path.display()));
    let result: Value = serde_json::from_slice(&checked(cmd.output()?)?)?;
    response.validate(&result)?;
    let original: Value = serde_json::from_slice(data)?;
    assert_eq!(
        result["runnerOutput"],
        json!({"bytes":data.len(),"document":original})
    );
    assert_eq!(
        result["validation"]["stdout"]
            .as_str()
            .ok_or("no validator stdout")?
            .as_bytes(),
        [data, b"\n"].concat()
    );
    let report = String::from_utf8(checked(cmd.arg("--explain").output()?)?)?;
    let divergences = usize::from(doc["model"]["key"] == "drawer");
    assert!(
        report
            .split("agent ")
            .next()
            .unwrap_or("")
            .contains(&format!("diverges-from-world: {divergences};"))
    );
    assert!(
        report.contains("replaces belief 1 because of event 2")
            && report.contains("leak-verdict: unverified")
    );

    let refused = |bad: &Value, rule: &str, path: &str| -> Result<()> {
        let out = run(
            Command::new("timeout")
                .arg("10")
                .arg(validator)
                .arg("--policies")
                .arg(policies),
            &to_jcs(bad)?,
        )?;
        assert_eq!(out.status.code(), Some(1));
        let faults: Value = serde_json::from_slice(&out.stdout)?;
        assert!(
            faults["faults"]
                .as_array()
                .ok_or("no faults")?
                .iter()
                .any(|f| f["rule"] == rule && f["path"] == path),
            "{rule} at {path}"
        );
        Ok(())
    };
    let mut bad = original.clone();
    bad["package"]["manifest"]["source"] = json!("edited");
    refused(&bad, "digest-matches", "package.manifest.digest")?;
    let mut bad = original.clone();
    let package = &mut bad["package"];
    package["beliefs"][1]["supersedes"]["because"] = json!(1);
    package["manifest"]
        .as_object_mut()
        .ok_or("manifest")?
        .remove("digest");
    package["manifest"]["digest"] = json!(format!("{:x}", Sha256::digest(to_jcs(package)?)));
    refused(
        &bad,
        "supersession-cause-new",
        "package.beliefs[belief_id=2].supersedes.because",
    )?;
    let mut bad = original;
    bad["private_source"] = json!(3);
    refused(&bad, "UnknownField", "private_source")
}
fn main() -> Result<()> {
    let args: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();
    if !matches!(args.len(), 1 | 3) {
        return Err("usage: check-preview UMS_ROOT [UMS_PROFILE ENACTION_VALIDATE]".into());
    }
    let schemas = args[0].join("adapters/enaction");
    let outer = Schema::load(&schemas.join("preview-request.schema.json"))?;
    let response = Schema::load(&schemas.join("preview-response.schema.json"))?;
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../ums");
    let inner = Schema::load(&here.join("model.schema.json"))?;
    let request = read_json(&here.join("no-tea.preview.json"))?;
    outer.validate(&request)?;
    inner.validate(&request["model"])?;
    assert_eq!(
        request["model"],
        json!({"scenario":"no-tea","key":"tin","lenChecks":false})
    );
    for (k, v) in [
        ("key", json!("unknown")),
        ("script", json!("no")),
        ("witness", json!("len")),
        ("lenChecks", json!(1)),
    ] {
        let mut bad = request.clone();
        bad["model"][k] = v;
        outer.validate(&bad)?;
        assert!(inner.validate(&bad["model"]).is_err());
        produce(&to_jcs(&bad)?, false)?;
    }
    for (k, v) in [
        ("seed", json!(true)),
        ("seed", json!(1)),
        ("profile", json!("other")),
        ("profileVersion", json!("2.0.0")),
    ] {
        let mut bad = request.clone();
        bad[k] = v;
        produce(&to_jcs(&bad)?, false)?;
    }
    let mut duplicate = br#"{"seed":0,"#.to_vec();
    duplicate.extend_from_slice(&to_jcs(&request)?[1..]);
    produce(&duplicate, false)?;
    for key in ["tin", "drawer"] {
        for checks in [false, true] {
            let mut doc = request.clone();
            doc["model"]["key"] = json!(key);
            doc["model"]["lenChecks"] = json!(checks);
            inner.validate(&doc["model"])?;
            let input = to_jcs(&doc)?;
            let data = produce(&input, true)?;
            assert_eq!(produce(&input, true)?, data);
            let mut output: Value = serde_json::from_slice(&data)?;
            assert_eq!(to_jcs(&output)?, data);
            let package = &mut output["package"];
            let digest = package["manifest"]
                .as_object_mut()
                .ok_or("manifest")?
                .remove("digest")
                .ok_or("digest")?;
            assert_eq!(digest, format!("{:x}", Sha256::digest(to_jcs(package)?)));
            let beliefs = &package["beliefs"];
            assert_eq!(beliefs[0]["status"], "suspected");
            assert_eq!(beliefs[0]["proposition"], beliefs[1]["proposition"]);
            assert_eq!(
                beliefs[1]["status"],
                if key == "tin" { "certain" } else { "rejected" }
            );
            assert_eq!(beliefs[1]["supersedes"], json!({"belief":1,"because":2}));
            let source = if checks { "checked" } else { "copied" };
            let mut expected = vec![
                format!("sop/key-at-{key}-at-opening"),
                format!("sop/note-named-{key}"),
                format!("sop/len-said-{source}"),
            ];
            if key == "drawer" {
                expected.push("sop/key-not-at-tin-at-opening".into());
            }
            expected.sort();
            assert_eq!(output["world_truth"], json!(expected));
            if let [_, studio, validator] = args.as_slice() {
                chain(
                    studio,
                    validator,
                    &response,
                    &here.join("policies.json"),
                    &doc,
                    &data,
                )?;
            }
            println!(
                "{key}, lenChecks={checks}: passed (external validators: {})",
                args.len() == 3
            );
        }
    }
    Ok(())
}
