use serde_json::{Value as Json, json};
use std::{collections::HashMap, fs, path::PathBuf};

use anyhow::{Result, anyhow};

use crate::preset::recipe::{ParameterType, Recipe};

pub mod actions;
pub mod recipe;
pub mod select;

#[derive(Debug)]
pub struct Preset {
    recipe: Recipe,
    base: Json,
}

impl Preset {
    pub fn load(base: &PathBuf, recipe: &PathBuf) -> Result<Self> {
        let base = fs::read_to_string(base)?;
        let recipe = fs::read_to_string(recipe)?;

        Ok(Self {
            recipe: Recipe::parse(&recipe)?,
            base: serde_json::from_str(&base)?,
        })
    }

    /// Returns the resulting EffectCraft project file after the preset is applied
    pub fn apply(&self, inputs: HashMap<String, String>) -> Result<Json> {
        let mut ctx = json!({
            "inputs": Self::resolve_inputs(&self.recipe, &inputs)?,
            "base": self.base.clone()
        });

        self.execute_actions(&mut ctx)?;

        Ok(ctx["base"].clone())
    }

    fn resolve_inputs(recipe: &Recipe, arguments: &HashMap<String, String>) -> Result<Json> {
        let mut out = serde_json::Map::new();

        for (name, kind) in &recipe.parameters {
            let v = arguments
                .get(name)
                .ok_or_else(|| anyhow!("missing argument to parameter: {name}"))?;

            let value = match kind {
                ParameterType::Text => Json::String(v.clone()),
            };

            out.insert(name.clone(), value);
        }

        Ok(Json::Object(out))
    }

    fn execute_actions(&self, mut ctx: &mut Json) -> Result<()> {
        for action in &self.recipe.actions {
            action.execute(&mut ctx)?;
        }

        Ok(())
    }
}
