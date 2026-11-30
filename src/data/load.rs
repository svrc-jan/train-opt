use std::{error::Error, fs::File};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Instance {
    pub trains: Vec<Vec<Operation>>,
    pub objective: Vec<Objective>,
}

#[derive(Deserialize)]
pub struct Operation {
    #[serde(default)]
    pub start_lb: u32,
    pub start_ub: Option<u32>,
    pub min_duration: u32,

    #[serde(default)]
    pub resources: Vec<ResourceUse>,
    pub successors: Vec<usize>,
}

#[derive(Deserialize)]
pub struct ResourceUse {
    pub resource: String,

    #[serde(default)]
    pub release_time: u32,
}

#[derive(Deserialize)]
pub struct Objective {
    #[serde(rename = "type")]
    pub kind: String,
    pub train: usize,
    pub operation: usize,

    #[serde(default)]
    pub threshold: u32,

    #[serde(default)]
    pub coeff: u32,

    #[serde(default)]
    pub increment: u32,
}

pub fn load_instance(path: &str) -> Result<Instance, Box<dyn Error>> {
    let file = File::open(path)?;
    let instance = serde_json::from_reader(file)?;
    Ok(instance)
}
