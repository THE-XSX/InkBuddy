use std::env;
use std::fs;
use std::path::Path;

fn extract_json_string(src: &str, key: &str) -> Option<String> {
    let needle = format!("\"{}\"", key);
    let idx = src.find(&needle)?;
    let rest = &src[idx + needle.len()..];
    let colon = rest.find(':')?;
    let after = rest[colon + 1..].trim_start();
    if !after.starts_with('"') {
        return None;
    }
    let inner = &after[1..];
    let end = inner.find('"')?;
    Some(inner[..end].to_string())
}

fn extract_json_string_array(src: &str, key: &str) -> Vec<String> {
    let needle = format!("\"{}\"", key);
    let Some(idx) = src.find(&needle) else {
        return Vec::new();
    };
    let rest = &src[idx + needle.len()..];
    let Some(open) = rest.find('[') else {
        return Vec::new();
    };
    let Some(close) = rest[open + 1..].find(']') else {
        return Vec::new();
    };
    let body = &rest[open + 1..open + 1 + close];
    let mut out = Vec::new();
    let mut cur = body;
    while let Some(s) = cur.find('"') {
        let after = &cur[s + 1..];
        let Some(e) = after.find('"') else {
            break;
        };
        let val = after[..e].trim();
        if !val.is_empty() {
            out.push(val.to_string());
        }
        cur = &after[e + 1..];
    }
    out
}

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let pets_dir = Path::new(&manifest_dir).join("assets").join("pets");
    let manifest_path = pets_dir.join("manifest.json");

    println!("cargo:rerun-if-changed=assets/pets/manifest.json");

    let manifest_raw = fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {}", manifest_path.display(), e));

    let pet_ids = extract_json_string_array(&manifest_raw, "pets");
    assert!(
        !pet_ids.is_empty(),
        "assets/pets/manifest.json must declare a non-empty \"pets\" array"
    );

    let default_id = extract_json_string(&manifest_raw, "default")
        .unwrap_or_else(|| pet_ids[0].clone());

    let mut out = String::new();
    out.push_str(&format!("pub const DEFAULT_PET_ID: &str = {:?};\n", default_id));
    out.push_str("pub const PET_ASSET_SOURCES: &[(&str, &str)] = &[\n");
    for id in &pet_ids {
        let json_rel = format!("assets/pets/{}.json", id);
        let json_abs = pets_dir.join(format!("{}.json", id));
        assert!(
            json_abs.exists(),
            "missing pet asset file referenced by manifest.json: {}",
            json_abs.display()
        );
        println!("cargo:rerun-if-changed={}", json_rel);
        out.push_str(&format!(
            "    ({:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{}\"))),\n",
            id, json_rel
        ));
    }
    out.push_str("];\n");

    let out_dir = env::var("OUT_DIR").unwrap();
    let dest = Path::new(&out_dir).join("pet_assets_gen.rs");
    fs::write(&dest, out).unwrap();
}
