use anyhow::{Context, Result};
use progenitor::{GenerationSettings, Generator};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

fn strip_schema_patterns(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            // Remove JSON Schema regex patterns (some TP-Link specs contain invalid ranges).
            map.remove("pattern");

            for (_k, v) in map.iter_mut() {
                strip_schema_patterns(v);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr.iter_mut() {
                strip_schema_patterns(v);
            }
        }
        _ => {}
    }
}

fn strip_multipart_form_data(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            map.remove("multipart/form-data");
            for v in map.values_mut() {
                strip_multipart_form_data(v);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr.iter_mut() {
                strip_multipart_form_data(v);
            }
        }
        _ => {}
    }
}

fn extract_path_params(path: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = path;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        if let Some(end) = after.find('}') {
            out.push(after[..end].to_string());
            rest = &after[end + 1..];
        } else {
            break;
        }
    }
    out
}

fn ensure_path_parameters(spec: &mut serde_json::Value) {
    let Some(paths) = spec.get_mut("paths").and_then(|p| p.as_object_mut()) else {
        return;
    };

    for (path, item) in paths.iter_mut() {
        let params = extract_path_params(path);
        if params.is_empty() {
            continue;
        }

        let Some(item_obj) = item.as_object_mut() else {
            continue;
        };

        let entry = item_obj
            .entry("parameters")
            .or_insert_with(|| serde_json::Value::Array(Vec::new()));

        let Some(arr) = entry.as_array_mut() else {
            continue;
        };

        for name in params {
            let exists = arr.iter().any(|p| {
                p.get("in")
                    .and_then(|v| v.as_str())
                    .is_some_and(|v| v == "path")
                    && p.get("name").and_then(|v| v.as_str()) == Some(name.as_str())
            });

            if !exists {
                arr.push(serde_json::json!({
                    "name": name,
                    "in": "path",
                    "required": true,
                    "schema": { "type": "string" }
                }));
            }
        }
    }
}

fn fix_schema_refs(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::String(r)) = map.get_mut("$ref") {
                const PREFIX: &str = "#/components/schemas/";
                if let Some(rest) = r.strip_prefix(PREFIX) {
                    // If the schema name itself contains '/', the spec should escape it as '~1'.
                    // Some TP-Link specs incorrectly leave it unescaped.
                    if rest.contains('/') && !rest.contains("~1") {
                        *r = format!("{}{}", PREFIX, rest.replace('/', "~1"));
                    }
                }
            }

            for (_k, v) in map.iter_mut() {
                fix_schema_refs(v);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr.iter_mut() {
                fix_schema_refs(v);
            }
        }
        _ => {}
    }
}

fn collect_schema_ref_names(value: &serde_json::Value, out: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(serde_json::Value::String(r)) = map.get("$ref") {
                const PREFIX: &str = "#/components/schemas/";
                if let Some(rest) = r.strip_prefix(PREFIX) {
                    // Keep the raw suffix as-is. Some upstream specs contain non-standard
                    // refs and typify's resolver expects the raw segment.
                    out.push(rest.to_string());
                }
            }
            for v in map.values() {
                collect_schema_ref_names(v, out);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr {
                collect_schema_ref_names(v, out);
            }
        }
        _ => {}
    }
}

fn ensure_schema_placeholders(spec: &mut serde_json::Value) {
    let mut refs = Vec::new();
    collect_schema_ref_names(spec, &mut refs);

    let schemas = spec
        .get_mut("components")
        .and_then(|c| c.get_mut("schemas"))
        .and_then(|s| s.as_object_mut());

    let Some(schemas) = schemas else {
        return;
    };

    for name in refs {
        if schemas.contains_key(&name) {
            continue;
        }

        schemas.insert(
            name,
            serde_json::json!({
                "type": "object",
                "additionalProperties": true,
                "description": "Placeholder schema inserted by omada-openapi-gen (upstream spec had a dangling $ref)."
            }),
        );
    }
}

fn collect_schema_refs_from_value(value: &serde_json::Value, out: &mut Vec<String>) {
    collect_schema_ref_names(value, out)
}

fn filter_spec_to_paths(spec: &mut serde_json::Value, keep_paths: &[&str]) {
    let Some(paths) = spec.get_mut("paths").and_then(|p| p.as_object_mut()) else {
        return;
    };

    let mut new_paths = serde_json::Map::new();
    for path in keep_paths {
        if let Some(v) = paths.get(*path) {
            new_paths.insert((*path).to_string(), v.clone());
        }
    }

    *paths = new_paths;

    // Reduce components.schemas to only what is reachable from the kept paths.
    let Some(all_schemas) = spec
        .get("components")
        .and_then(|c| c.get("schemas"))
        .and_then(|s| s.as_object())
        .cloned()
    else {
        return;
    };

    let mut needed: Vec<String> = Vec::new();
    collect_schema_refs_from_value(spec, &mut needed);

    let mut kept = serde_json::Map::new();
    let mut queue: Vec<String> = needed;
    let mut seen: HashMap<String, ()> = HashMap::new();

    while let Some(name) = queue.pop() {
        if seen.contains_key(&name) {
            continue;
        }
        seen.insert(name.clone(), ());

        if let Some(schema) = all_schemas.get(&name) {
            kept.insert(name.clone(), schema.clone());

            let mut refs = Vec::new();
            collect_schema_refs_from_value(schema, &mut refs);
            queue.extend(refs);
        }
    }

    // Ensure components.schemas exists and set it to the reduced set.
    let components = spec
        .as_object_mut()
        .expect("spec must be a JSON object")
        .entry("components")
        .or_insert_with(|| serde_json::Value::Object(serde_json::Map::new()));

    let components_obj = components
        .as_object_mut()
        .expect("components must be a JSON object");

    components_obj.insert("schemas".to_string(), serde_json::Value::Object(kept));
}

fn canonical_rust_type_name(schema_key: &str) -> String {
    // Approximate the identifier normalization performed by typify/progenitor.
    // Split on non-alphanumeric boundaries and TitleCase each segment.
    //
    // If the schema key is already a single alphanumeric segment (e.g. "GatewayInfo"),
    // typify largely preserves internal capitalization. We mirror that to better
    // detect collisions like "Gateway Info" vs "GatewayInfo".
    if schema_key.chars().all(|c| c.is_ascii_alphanumeric()) {
        return schema_key.to_string();
    }

    let mut out = String::new();
    let mut current = String::new();

    for ch in schema_key.chars() {
        if ch.is_ascii_alphanumeric() {
            current.push(ch);
        } else if !current.is_empty() {
            push_title_case(&mut out, &current);
            current.clear();
        }
    }
    if !current.is_empty() {
        push_title_case(&mut out, &current);
    }

    out
}

fn push_title_case(out: &mut String, segment: &str) {
    let mut chars = segment.chars();
    let Some(first) = chars.next() else {
        return;
    };
    out.push(first.to_ascii_uppercase());
    for ch in chars {
        out.push(ch.to_ascii_lowercase());
    }
}

fn rewrite_schema_ref(value: &mut serde_json::Value, old: &str, new: &str) {
    match value {
        serde_json::Value::Object(map) => {
            for (_k, v) in map.iter_mut() {
                rewrite_schema_ref(v, old, new);
            }

            if let Some(serde_json::Value::String(r)) = map.get_mut("$ref") {
                let needle = format!("#/components/schemas/{}", old);
                if r == &needle {
                    *r = format!("#/components/schemas/{}", new);
                }
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr.iter_mut() {
                rewrite_schema_ref(v, old, new);
            }
        }
        _ => {}
    }
}

fn disambiguate_schema_names(spec: &mut serde_json::Value) {
    // Build a rename plan while holding a mutable borrow to the schema map.
    // We then drop that borrow before rewriting $ref values throughout the spec.
    let renames: Vec<(String, String)> = {
        let Some(schemas) = spec
            .get_mut("components")
            .and_then(|c| c.get_mut("schemas"))
            .and_then(|s| s.as_object_mut())
        else {
            return;
        };

        // We iterate over a snapshot of keys so we can mutate the map.
        let keys: Vec<String> = schemas.keys().cloned().collect();

        let mut seen: HashMap<String, usize> = HashMap::new();
        let mut renames: Vec<(String, String)> = Vec::new();

        for key in keys {
            let canon = canonical_rust_type_name(&key);
            let entry = seen.entry(canon).or_insert(0);
            *entry += 1;

            if *entry > 1 {
                // Ensure the new key changes the canonical Rust name.
                // Appending "VariantN" is stable and should avoid collisions.
                let new_key = format!("{} Variant{}", key, *entry);
                renames.push((key, new_key));
            }
        }

        for (old, new) in &renames {
            if let Some(value) = schemas.remove(old) {
                schemas.insert(new.clone(), value);
            }
        }

        renames
    };

    for (old, new) in renames {
        rewrite_schema_ref(spec, &old, &new);
    }
}

fn fix_known_enum_variant_collisions(mut code: String) -> String {
    // The Omada spec includes enums with both "SFP" and "SFP+" values.
    // typify normalizes both to the Rust identifier `Sfp`, producing invalid code.
    // Rename the "SFP+" variant to `SfpPlus` while keeping the serde rename.
    code = code.replace(
        "#[serde(rename = \"SFP+\")]\n        Sfp,",
        "#[serde(rename = \"SFP+\")]\n        SfpPlus,",
    );
    code = code.replace(
        "Self::Sfp => \"SFP+\".to_string(),",
        "Self::SfpPlus => \"SFP+\".to_string(),",
    );
    code = code.replace(
        "\"SFP+\" => Ok(Self::Sfp),",
        "\"SFP+\" => Ok(Self::SfpPlus),",
    );
    code
}

fn workspace_root() -> PathBuf {
    // crates/omada-openapi-gen -> crates -> workspace
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("expected workspace root")
        .to_path_buf()
}

fn main() -> Result<()> {
    let root = workspace_root();
    let spec_path = root.join("openapi/omada.json");
    let out_path = root.join("crates/omada-openapi/src/generated.rs");

    let spec_text = fs::read_to_string(&spec_path)
        .with_context(|| format!("failed to read OpenAPI spec at {}", spec_path.display()))?;

    let mut spec_value: serde_json::Value = serde_json::from_str(&spec_text)
        .with_context(|| format!("failed to parse OpenAPI JSON at {}", spec_path.display()))?;

    // Keep the generation surface area focused on inventory + site/wireless/radio/LAN management.
    // This avoids a large class of upstream schema issues (naming collisions, invalid enums, etc.).
    filter_spec_to_paths(
        &mut spec_value,
        &[
            "/openapi/v1/{omadacId}/sites",
            "/openapi/v1/{omadacId}/sites/{siteId}/devices",
            "/openapi/v1/{omadacId}/sites/{siteId}/clients",
            "/openapi/v1/{omadacId}/logs/alerts",
            "/openapi/v1/{omadacId}/sites/{siteId}/roaming",
            "/openapi/v1/{omadacId}/sites/{siteId}/band-steering",
            "/openapi/v1/{omadacId}/sites/{siteId}/wireless-network/wlans",
            "/openapi/v1/{omadacId}/sites/{siteId}/wireless-network/wlans/{wlanId}/ssids",
            "/openapi/v1/{omadacId}/sites/{siteId}/wireless-network/wlans/{wlanId}/ssids/{ssidId}",
            "/openapi/v1/{omadacId}/sites/{siteId}/wireless-network/wlans/{wlanId}/ssids/{ssidId}/update-basic-config",
            "/openapi/v1/{omadacId}/sites/{siteId}/wireless-network/wlans/{wlanId}/ssids/{ssidId}/update-multicast-config",
            "/openapi/v1/{omadacId}/sites/{siteId}/aps/{apMac}/radios",
            "/openapi/v1/{omadacId}/sites/{siteId}/aps/{apMac}/radio-config",
            "/openapi/v1/{omadacId}/sites/{siteId}/lan-networks",
            "/openapi/v1/{omadacId}/sites/{siteId}/lan-networks/{networkId}",
            "/openapi/v1/{omadacId}/sites/{siteId}/setting/service/dhcp",
            "/openapi/v1/{omadacId}/sites/{siteId}/setting/service/dhcp/{mac}",
        ],
    );

    strip_schema_patterns(&mut spec_value);
    strip_multipart_form_data(&mut spec_value);
    ensure_path_parameters(&mut spec_value);
    fix_schema_refs(&mut spec_value);
    ensure_schema_placeholders(&mut spec_value);
    disambiguate_schema_names(&mut spec_value);

    let spec: openapiv3::OpenAPI = serde_json::from_value(spec_value).with_context(|| {
        format!(
            "failed to deserialize OpenAPI model at {}",
            spec_path.display()
        )
    })?;

    let settings = GenerationSettings::default();
    let mut generator = Generator::new(&settings);

    let tokens = generator
        .generate_tokens(&spec)
        .context("failed to generate client tokens from OpenAPI spec")?;

    let syntax: syn::File = syn::parse2(tokens).context("failed to parse generated tokens")?;
    let code = fix_known_enum_variant_collisions(prettyplease::unparse(&syntax));

    let header = "// This file is generated. Do not edit by hand.\n// Run: cargo run -p omada-openapi-gen\n\n";
    fs::write(&out_path, format!("{}{}", header, code))
        .with_context(|| format!("failed to write {}", out_path.display()))?;

    Ok(())
}
