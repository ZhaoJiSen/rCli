use std::fs;
use csv::Reader;
use anyhow::Result;
use clap::Parser;
use serde::{Serialize, Deserialize};
use serde_json::{to_string_pretty};
use rcli::{Opts, process_csv, SubCommand};



fn main() -> Result<()> {
    let opts = Opts::parse();

    match opts.cmd {
        SubCommand::Csv(opts) => {
            process_csv(&opts);
        }
    }

    Ok(())
}
