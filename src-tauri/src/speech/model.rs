//! Finds the voice model: the operator's own, or the one Selah comes with.

use std::path::{Path, PathBuf};

/// The first folder that really holds a model.
///
/// `configured` comes from Settings, `data_dir` is where earlier versions
/// asked for a model to be put, and the rest is what the installer brought.
pub fn find(
    configured: Option<&str>,
    data_dir: &Path,
    resource_dir: Option<&Path>,
) -> Option<PathBuf> {
    let mut folders: Vec<PathBuf> = Vec::new();
    folders.extend(configured.filter(|p| !p.is_empty()).map(PathBuf::from));
    folders.push(data_dir.to_path_buf());
    if let Some(dir) = resource_dir {
        folders.push(dir.join("resources").join("voice"));
        folders.push(dir.join("voice"));
    }
    if let Some(dir) = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
    {
        folders.push(dir.join("resources").join("voice"));
    }
    #[cfg(debug_assertions)]
    folders.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/voice"));
    folders.into_iter().find(|dir| holds_a_model(dir))
}

fn holds_a_model(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    let names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    let has = |start: &str, end: &str| {
        names
            .iter()
            .any(|name| name.starts_with(start) && name.ends_with(end))
    };
    has("encoder_model", ".onnx") && has("decoder_model", ".onnx") && has("tokenizer", ".json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_or_missing_folder_gives_way_to_the_bundled_model() {
        let root = std::env::temp_dir().join(format!("selah-voice-{}", std::process::id()));
        let (own, data, bundled) = (
            root.join("own"),
            root.join("data"),
            root.join("resources/voice"),
        );
        for dir in [&own, &data, &bundled] {
            std::fs::create_dir_all(dir).unwrap();
        }
        let fill = |dir: &Path| {
            for name in [
                "encoder_model_quantized.onnx",
                "decoder_model.onnx",
                "tokenizer.json",
            ] {
                std::fs::write(dir.join(name), b"x").unwrap();
            }
        };
        let own_path = own.to_str();

        fill(&bundled);
        assert_eq!(find(own_path, &data, Some(&root)), Some(bundled.clone()));
        assert_eq!(
            find(Some("/gone"), &data, Some(&root)),
            Some(bundled.clone())
        );
        assert_eq!(find(None, &data, Some(&root)), Some(bundled));
        fill(&own);
        assert_eq!(find(own_path, &data, Some(&root)), Some(own));

        std::fs::remove_dir_all(&root).ok();
    }
}
