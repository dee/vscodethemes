use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Deserialize, Serialize)]
pub struct VsCodeTheme {
    name: Option<String>,
    #[serde(rename = "type")]
    theme_type: Option<String>,
    colors: Option<HashMap<String, String>>,
    #[serde(rename = "tokenColors")]
    token_colors: Option<Vec<Value>>,
}

fn get_themes_dir(app_name: &str) -> PathBuf {
    #[cfg(target_os = "linux")]
    {
        let mut path = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("~/.local/share"));
        path.push(app_name);
        path.push("themes");
        path
    }

    #[cfg(target_os = "macos")]
    {
        let mut path = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("~/Library/Application Support"));
        path.push(app_name);
        path.push("themes");
        path
    }

    #[cfg(target_os = "windows")]
    {
        let mut path = dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("%APPDATA%"));
        path.push(app_name);
        path.push("themes");
        path
    }
}

// Making directory if not exists
fn ensure_themes_dir(app_name: &str) -> std::io::Result<PathBuf> {
    let path = get_themes_dir(app_name);
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn it_works() {
    //     let result = add(2, 2);
    //     assert_eq!(result, 4);
    // }
}
