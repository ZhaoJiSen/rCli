use std::fs;
use csv::Reader;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::to_string_pretty;
use crate::opts::CsvOpts;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Player {
    #[serde(rename = "Kit Number")]
    kit: u8,

    #[serde(rename = "DOB")]
    dob: String,

    name: String,

    position: String,

    nationality: String,
}

pub fn process_csv(opts: &CsvOpts) -> Result<()> {
    let mut reader = Reader::from_path(&opts.input)?;
    let mut ret = Vec::with_capacity(128);

    for res in reader.deserialize() {
        let player: Player = res?;
        ret.push(player);
    }

    let json = to_string_pretty(&ret)?;
    fs::write(&opts.output, json)?;

    Ok(())
}