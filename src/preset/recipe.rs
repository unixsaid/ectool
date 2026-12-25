/*!
 * Parses recipe file into a structured and typed representation
 */

use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;

use crate::preset::select::{Select, deserialize_select};

/// A recipe describes a configuration, inputs, and actions
/// that needs to be performed onto the base project.
#[derive(Debug, Deserialize)]
pub struct Recipe {
    #[serde(default)]
    pub parameters: HashMap<String, ParameterType>,
    #[serde(default)]
    pub actions: Vec<Action>,
}

impl Recipe {
    pub fn parse(src: &str) -> Result<Self> {
        Ok(toml::from_str(src)?)
    }
}

/// The kind of input accepted by a recipe.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ParameterType {
    Text,
}

/// A value that can be assigned to a field or used in a selector.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Text(String),
    Selector(Selector),
}

#[derive(Debug, Deserialize)]
pub struct Selector {
    #[serde(deserialize_with = "deserialize_select")]
    pub selector: Vec<Select>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields, tag = "do", rename_all = "snake_case")]
pub enum Action {
    SetField {
        #[serde(deserialize_with = "deserialize_select")]
        selector: Vec<Select>,
        value: Value,
    },
}
