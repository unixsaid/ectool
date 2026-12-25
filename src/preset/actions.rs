use thiserror::Error;

use crate::preset::{
    recipe::{Action, Value},
    select::{ResolveError, Select, get, get_mut},
};
use serde_json::Value as Json;

#[derive(Debug, Error)]
pub enum ActionError {
    #[error(transparent)]
    Resolve(#[from] ResolveError),
}

impl Action {
    pub fn execute(&self, ctx: &mut Json) -> Result<(), ActionError> {
        match self {
            Self::SetField { selector, value } => Self::set_field(ctx, selector, value)?,
        }

        Ok(())
    }

    fn set_field(ctx: &mut Json, selector: &Vec<Select>, value: &Value) -> Result<(), ActionError> {
        let val = resolve_value(ctx, value)?;
        *get_mut(ctx, selector)? = val;
        Ok(())
    }
}

fn resolve_value(ctx: &Json, value: &Value) -> Result<Json, ActionError> {
    Ok(match value {
        Value::Bool(b) => Json::from(*b),
        Value::Float(f) => Json::from(*f),
        Value::Int(i) => Json::from(*i),
        Value::Text(t) => Json::from(t.clone()),
        Value::Selector(s) => get(ctx, &s.selector)?.clone(),
    })
}
