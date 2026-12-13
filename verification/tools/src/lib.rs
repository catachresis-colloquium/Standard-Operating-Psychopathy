use boon::{Compiler, Draft, SchemaIndex, Schemas};
use serde_json::Value;
use std::{error::Error, fs, path::Path};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct Schema {
    schemas: Schemas,
    index: SchemaIndex,
}

impl Schema {
    pub fn load(path: &Path) -> Result<Self> {
        let mut compiler = Compiler::new();
        compiler.set_default_draft(Draft::V2020_12);
        let name = "urn:sop:verification:schema";
        compiler.add_resource(name, read_json(path)?)?;
        let mut schemas = Schemas::new();
        let index = compiler.compile(name, &mut schemas)?;
        Ok(Self { schemas, index })
    }

    pub fn validate(&self, value: &Value) -> Result<()> {
        self.schemas
            .validate(value, self.index)
            .map_err(|e| format!("{e:#}").into())
    }
}

pub fn read_json(path: &Path) -> Result<Value> {
    Ok(ijson_jcs::parse_json_bytes(
        &fs::read(path)?,
        ijson_jcs::JsonMode::Strict,
    )?)
}
