//! Author-only UMS producer. The player executable never links this crate.
use ijson_jcs::{JsonMode, parse_json_bytes, to_jcs};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use sop_verification::Result;
use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::process::Command;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    adapter_contract: String,
    profile: String,
    profile_version: String,
    seed: u64,
    model: Model,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Model {
    scenario: String,
    key: String,
    len_checks: bool,
}

fn run() -> Result<()> {
    let mut request = None;
    let mut output = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(flag) = args.next() {
        let target = match flag.to_str() {
            Some("--request") if request.is_none() => &mut request,
            Some("--emit-epistemic") if output.is_none() => &mut output,
            _ => return Err("unsupported or repeated argument".into()),
        };
        *target = Some(PathBuf::from(args.next().ok_or("missing path")?));
    }
    let output = output.ok_or("missing --emit-epistemic")?;
    let input: Box<dyn Read> = match request {
        Some(path) => Box::new(File::open(path)?),
        None => Box::new(io::stdin().lock()),
    };
    let mut buf = Vec::new();
    input.take(4097).read_to_end(&mut buf)?;
    if buf.len() > 4096 {
        return Err("oversize request".into());
    }
    let req: Request = serde_json::from_value(parse_json_bytes(&buf, JsonMode::Strict)?)?;
    let model = req.model;
    if req.adapter_contract != "ums-enaction-preview/1"
        || req.profile != "sop-ward"
        || req.profile_version != "0.1.0"
        || req.seed != 0
        || model.scenario != "no-tea"
        || !matches!(model.key.as_str(), "tin" | "drawer")
    {
        return Err("unsupported ward request".into());
    }
    let data = to_jcs(&envelope(&model)?)?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?
        .write_all(&data)?;
    Ok(())
}

fn envelope(model: &Model) -> Result<Value> {
    let key = &model.key;
    let source = if model.len_checks {
        "checked"
    } else {
        "copied"
    };
    let exe = std::env::current_exe()?;
    let author = exe
        .parent()
        .ok_or("missing binary directory")?
        .join("examples/author");
    let result = Command::new("timeout")
        .arg("5")
        .arg(author)
        .args([key.as_str(), source])
        .output()?;
    if !result.status.success() {
        return Err("Rust author example failed".into());
    }
    let text = std::str::from_utf8(&result.stdout)?;
    let steps: &[&str] = if key == "tin" {
        &["recall", "found", "read", "answer"]
    } else {
        &["recall", "empty", "found", "read", "answer"]
    };
    if text.lines().count() != steps.len() || text.lines().next() != Some("0 recall tin") {
        return Err("wrong morning experiment".into());
    }
    let mut events = Vec::new();
    let mut beliefs = Vec::new();
    let mut truths = BTreeSet::new();
    for (i, (line, expected)) in text.lines().zip(steps).enumerate() {
        let fields = line.split_whitespace().collect::<Vec<_>>();
        let [tick, action, value] = fields.as_slice() else {
            return Err("invalid author row".into());
        };
        if action != expected {
            return Err("unexpected author action".into());
        }
        let tick: u64 = tick.parse()?;
        let id = i + 1;
        let claim = match *action {
            "read" if *value == key => format!("sop/note-named-{key}"),
            "answer" if *value == source => format!("sop/len-said-{source}"),
            "recall" if *value == "tin" => format!("sop/key-at-{value}-at-opening"),
            "empty" if *value == "tin" && key == "drawer" => {
                format!("sop/key-at-{value}-at-opening")
            }
            "found" if *value == key => format!("sop/key-at-{value}-at-opening"),
            _ => return Err("unexpected observation in fixed scenario".into()),
        };
        let (who, origin, kind, status, lower, upper) = match *action {
            "recall" => ("margaret", "memory", "inference", "suspected", 4000, 8000),
            "empty" => ("margaret", "inspection", "observation", "rejected", 0, 0),
            "found" => (
                "margaret",
                "inspection",
                "observation",
                "certain",
                10000,
                10000,
            ),
            "read" => ("dennis", "board", "communication", "certain", 10000, 10000),
            "answer" => ("dennis", "len", "communication", "certain", 10000, 10000),
            _ => unreachable!(),
        };
        let observed = if *action == "empty" {
            format!("sop/key-not-at-{value}-at-opening")
        } else {
            claim.clone()
        };
        if *action != "recall" || *value == key {
            truths.insert(observed.clone());
        }
        let subject = if origin == "len" {
            json!({"agent":"len"})
        } else {
            json!("world")
        };
        events.push(json!({"event_id":id,"sequence":id,"tick":tick,"kind":kind,"observer":who,
            "subject":subject,"proposition":observed,"confidence":if *action=="recall"{4000}else{10000},
            "provenance":{"origin":origin}}));
        let mut belief = json!({"belief_id":id,"bearer":who,"status":status,"proposition":claim,
            "confidence":{"belief":lower,"plausibility":upper},"source_events":[id],"valid_from":tick});
        if id == 2 {
            belief["supersedes"] = json!({"belief":1,"because":id});
        }
        beliefs.push(belief);
    }
    let kernel = json!({"major":2,"minor":0});
    let version = json!({"major":0,"minor":1});
    let mut package = json!({"manifest":{"kernel_version":kernel,"schema_version":version,
        "migration_from":version,"profile":{"id":"sop-ward","version":version,"targets_kernel":kernel},
        "seed":{"fixed":0},"source":format!("sop-ward:no-tea/{key}/{source}"),
        "guarantees":["sop-ward/replay-deterministic"]},"events":events,"beliefs":beliefs});
    package["manifest"]["digest"] = json!(format!("{:x}", Sha256::digest(to_jcs(&package)?)));
    Ok(json!({"contract":"enaction-runner-output/2","package":package,"world_truth":truths}))
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Ward preview failed: {error}");
        std::process::exit(1);
    }
}
