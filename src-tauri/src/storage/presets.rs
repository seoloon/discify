use serde_json::Value;
use tauri::AppHandle;

use crate::errors::{AppError, AppResult};
use crate::storage::settings;

/// Sanity limit on imported preset JSON — a legitimate theme is a few KB at
/// most; this only exists to reject pathological/malicious input before it
/// ever reaches serde_json or disk.
pub const MAX_PRESET_JSON_BYTES: usize = 64 * 1024;

/// Structural validation only: Rust doesn't know or care about the theme
/// schema's fields, but it does enforce that a preset is a JSON object with
/// a non-empty string `id` and `name` before it's allowed to persist —
/// anything more specific (color formats, numeric ranges, enum values) is
/// sanitized by the frontend when it applies a theme.
fn validate_shape(value: &Value) -> AppResult<()> {
    let obj = value
        .as_object()
        .ok_or_else(|| AppError::Settings("Le preset doit être un objet JSON.".into()))?;

    let has_non_empty_string = |key: &str| {
        obj.get(key)
            .and_then(Value::as_str)
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
    };

    if !has_non_empty_string("id") {
        return Err(AppError::Settings("Le preset doit avoir un \"id\" non vide.".into()));
    }
    if !has_non_empty_string("name") {
        return Err(AppError::Settings("Le preset doit avoir un \"name\" non vide.".into()));
    }

    Ok(())
}

fn preset_id(value: &Value) -> &str {
    value.get("id").and_then(Value::as_str).unwrap_or_default()
}

pub fn list_custom(app: &AppHandle) -> AppResult<Vec<Value>> {
    Ok(settings::load(app)?.presets.custom_presets)
}

pub fn get_active_id(app: &AppHandle) -> AppResult<String> {
    Ok(settings::load(app)?.presets.active_preset_id)
}

pub fn set_active_id(app: &AppHandle, preset_id_value: String) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current.presets.active_preset_id = preset_id_value;
    settings::save(app, &current)
}

/// Inserts or replaces (by id) a custom preset.
pub fn upsert(app: &AppHandle, preset: Value) -> AppResult<()> {
    validate_shape(&preset)?;
    let mut current = settings::load(app)?;
    let id = preset_id(&preset).to_string();
    current.presets.custom_presets.retain(|p| preset_id(p) != id);
    current.presets.custom_presets.push(preset);
    settings::save(app, &current)
}

pub fn delete(app: &AppHandle, preset_id_value: &str) -> AppResult<()> {
    let mut current = settings::load(app)?;
    current
        .presets
        .custom_presets
        .retain(|p| preset_id(p) != preset_id_value);
    if current.presets.active_preset_id == preset_id_value {
        current.presets.active_preset_id = default_active_preset();
    }
    settings::save(app, &current)
}

fn default_active_preset() -> String {
    "minimal".to_string()
}

/// Parses and validates a preset from raw JSON text (an import), enforcing
/// the size limit before anything else touches the string.
pub fn parse_import(raw: &str) -> AppResult<Value> {
    if raw.len() > MAX_PRESET_JSON_BYTES {
        return Err(AppError::Settings(format!(
            "Fichier de preset trop volumineux (max {} Ko).",
            MAX_PRESET_JSON_BYTES / 1024
        )));
    }
    let value: Value = serde_json::from_str(raw)
        .map_err(|e| AppError::Settings(format!("JSON de preset invalide : {e}")))?;
    validate_shape(&value)?;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn valid_shape_passes() {
        let preset = json!({"id": "abc", "name": "Test", "theme": {}});
        assert!(validate_shape(&preset).is_ok());
    }

    #[test]
    fn missing_id_is_rejected() {
        let preset = json!({"name": "Test"});
        assert!(validate_shape(&preset).is_err());
    }

    #[test]
    fn empty_id_is_rejected() {
        let preset = json!({"id": "   ", "name": "Test"});
        assert!(validate_shape(&preset).is_err());
    }

    #[test]
    fn missing_name_is_rejected() {
        let preset = json!({"id": "abc"});
        assert!(validate_shape(&preset).is_err());
    }

    #[test]
    fn non_object_json_is_rejected() {
        assert!(validate_shape(&json!("just a string")).is_err());
        assert!(validate_shape(&json!(42)).is_err());
        assert!(validate_shape(&json!([1, 2, 3])).is_err());
    }

    #[test]
    fn oversized_import_is_rejected_before_parsing() {
        let huge = format!(r#"{{"id":"a","name":"{}"}}"#, "x".repeat(MAX_PRESET_JSON_BYTES));
        assert!(parse_import(&huge).is_err());
    }

    #[test]
    fn valid_import_parses_and_validates() {
        let json_str = "{\"id\":\"my-preset\",\"name\":\"Mine\",\"theme\":{\"colors\":{\"accent\":\"#ff0000\"}}}";
        let result = parse_import(json_str).expect("should parse");
        assert_eq!(result["id"], "my-preset");
        assert_eq!(result["name"], "Mine");
    }

    #[test]
    fn malformed_json_import_is_rejected() {
        assert!(parse_import("{ not valid json").is_err());
    }

    #[test]
    fn well_formed_json_missing_required_fields_is_still_rejected() {
        assert!(parse_import(r#"{"theme": {}}"#).is_err());
    }
}
