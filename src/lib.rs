//! Rainbow YAML Keys for OpenIDE.
//!
//! The host sends a bounded slice of the editor's YAML tree. This plugin
//! colours mapping keys and does not parse.

mod highlighting;

use highlighting::{DEFAULT_COLOR_COUNT, DEFAULT_ENABLED, highlight_with, normalize_color_count};
use openidea_plugin::syntax_decorations::{SyntaxDecorationRequest, SyntaxDecorations, SyntaxMark};
use openidea_plugin::{Error, Invocation, Plugin, host, register_plugin};

const CONFIGURE: &str = "configure";

#[derive(Default)]
pub struct RainbowYamlKeys;

impl RainbowYamlKeys {
    fn enabled() -> bool {
        host::setting_bool("enabled").unwrap_or(DEFAULT_ENABLED)
    }

    fn colors() -> u32 {
        normalize_color_count(
            host::setting_number("colorCount").or(Some(f64::from(DEFAULT_COLOR_COUNT))),
        )
    }

    fn color_list(key: &str) -> Vec<String> {
        let Some(raw) = host::setting(key) else {
            return Vec::new();
        };
        serde_json::from_str::<Vec<serde_json::Value>>(&raw)
            .unwrap_or_default()
            .into_iter()
            .map(|value| value.as_str().unwrap_or("").to_owned())
            .collect()
    }
}

impl Plugin for RainbowYamlKeys {
    fn run_command(
        &mut self,
        id: &str,
        _: &Invocation,
        _: Option<&str>,
    ) -> Result<Option<String>, Error> {
        if id != CONFIGURE {
            return Err(Error::NotFound(id.into()));
        }
        // The settings WIT interface can read a value and open Settings. It
        // has no write. Opening the page is the action the current API allows.
        host::open_settings(None)?;
        Ok(Some(
            "OpenIDE plugins cannot change their own settings yet. Settings is open; edit Enabled, the colour count, or a hex colour there. Clearing a colour cell restores that pastel default. The editor picks the new value up without a restart.".into(),
        ))
    }
}

impl SyntaxDecorations for RainbowYamlKeys {
    fn syntax_decorations(&mut self, request: &SyntaxDecorationRequest) -> Vec<SyntaxMark> {
        if !Self::enabled() {
            return Vec::new();
        }
        highlight_with(
            &request.nodes,
            &request.ranges,
            Self::colors(),
            &Self::color_list("colorsDark"),
            &Self::color_list("colorsLight"),
        )
    }
}

register_plugin!(RainbowYamlKeys, syntax_decorations);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highlighting::fixtures::{self, range_of};
    use crate::highlighting::{Swatch, swatch};
    use openidea_plugin::mock::MockHost;
    use openidea_plugin::syntax_decorations::SyntaxForeground;
    use openidea_plugin::syntax_decorations::{SyntaxDocument, SyntaxNode};
    use std::fs;

    fn paint(color: Swatch) -> SyntaxForeground {
        SyntaxForeground {
            dark: color.dark,
            light: color.light,
        }
    }

    fn utf16_len(source: &str) -> u32 {
        source.chars().map(|ch| ch.len_utf16() as u32).sum()
    }

    fn request(sample: &fixtures::Sample) -> SyntaxDecorationRequest {
        SyntaxDecorationRequest {
            document: SyntaxDocument {
                path: "/project/app.yaml".into(),
                language: "yaml".into(),
                version: 3,
            },
            ranges: vec![range_of(sample.source, 0, utf16_len(sample.source))],
            nodes: sample.nodes.clone(),
        }
    }

    #[test]
    fn the_manifest_declares_yaml_only_and_the_published_command() {
        let root = env!("CARGO_MANIFEST_DIR");
        let manifest = fs::read_to_string(format!("{root}/plugin.toml")).unwrap();
        assert!(manifest.contains("id = \"fsk.rainbow-yaml-keys\""));
        assert!(manifest.contains("engines.openidea = \"^1.20\""));
        assert!(manifest.contains("version = \"0.1.0\""));
        assert!(manifest.contains("kinds = [\"syntax-decorations\"]"));
        assert!(manifest.contains("languages = [\"yaml\"]"));
        assert!(!manifest.contains("\"javascript\""));
        assert!(!manifest.contains("\"java\""));
        assert!(!manifest.contains("\"markdown\""));
        assert!(!manifest.contains("\"helm"));
        assert!(manifest.contains("id = \"configure\""));
        assert!(manifest.contains("title = \"Configure Rainbow YAML Keys\""));
        assert!(manifest.contains("required = [\"editor.read\"]"));
        assert!(!manifest.contains("optional"));
        assert!(!manifest.contains("net:"));
        assert!(!manifest.contains("process:"));
        assert!(!manifest.contains("keymaps"));
        let schema = fs::read_to_string(format!("{root}/settings.schema.json")).unwrap();
        assert!(schema.contains("\"enabled\""));
        assert!(schema.contains("\"default\": true"));
        assert!(schema.contains("\"colorCount\""));
        assert!(schema.contains("\"type\": \"integer\""));
        assert!(schema.contains("\"default\": 15"));
        assert!(schema.contains("\"colorsDark\""));
        assert!(schema.contains("\"colorsLight\""));
        assert!(schema.contains("\"#80CBC4\""));
        assert!(schema.contains("\"#23766F\""));
    }

    #[test]
    fn defaults_paint_and_a_disabled_setting_returns_no_marks() {
        let host = MockHost::install();
        let sample = fixtures::root();
        let mut plugin = RainbowYamlKeys;
        let marks = plugin.syntax_decorations(&request(&sample));
        assert_eq!(marks.len(), 2);
        assert!(marks[0].token.is_empty());
        assert_eq!(marks[0].foreground, Some(paint(swatch(0))));
        assert_eq!(marks[1].foreground, Some(paint(swatch(0))));

        host.set_setting("enabled", "false");
        assert!(plugin.syntax_decorations(&request(&sample)).is_empty());
    }

    #[test]
    fn a_color_count_setting_is_read_on_the_next_request() {
        let host = MockHost::install();
        host.set_setting("colorCount", "2");
        let sample = fixtures::eight();
        let marks = RainbowYamlKeys.syntax_decorations(&request(&sample));
        let colors: Vec<_> = marks.into_iter().map(|mark| mark.foreground).collect();
        assert_eq!(
            colors,
            [0, 1, 0, 1, 0, 1, 0, 1]
                .map(|index| Some(paint(swatch(index))))
                .to_vec()
        );

        host.set_setting("colorCount", "9");
        let chosen = RainbowYamlKeys.syntax_decorations(&request(&sample));
        assert_eq!(chosen[4].foreground, Some(paint(swatch(4))));
        assert_eq!(chosen[5].foreground, Some(paint(swatch(5))));

        host.set_setting("colorCount", "5");
        let legacy = RainbowYamlKeys.syntax_decorations(&request(&sample));
        assert_eq!(legacy[4].foreground, Some(paint(swatch(4))));
        assert_eq!(legacy[5].foreground, Some(paint(swatch(0))));

        host.set_setting("colorCount", "99");
        let clamped = RainbowYamlKeys.syntax_decorations(&request(&sample));
        assert_eq!(clamped[0].foreground, Some(paint(swatch(0))));
        assert_eq!(clamped[7].foreground, Some(paint(swatch(7))));
    }

    #[test]
    fn a_custom_palette_is_read_per_slot_and_bad_entries_fall_back() {
        let host = MockHost::install();
        host.set_setting("colorsDark", r##"["#112233","not-a-color",""]"##);
        host.set_setting("colorsLight", r##"["#445566"]"##);
        let marks = RainbowYamlKeys.syntax_decorations(&request(&fixtures::root()));
        assert_eq!(
            marks[0].foreground,
            Some(SyntaxForeground {
                dark: "#112233".into(),
                light: "#445566".into(),
            })
        );
        host.set_setting("colorsDark", "not-json");
        host.set_setting("colorsLight", "");
        let fallback = RainbowYamlKeys.syntax_decorations(&request(&fixtures::root()));
        assert_eq!(fallback[0].foreground, Some(paint(swatch(0))));
    }

    #[test]
    fn the_configure_command_opens_settings_and_leaves_the_value_unchanged() {
        let host = MockHost::install();
        let mut plugin = RainbowYamlKeys;
        let message = plugin
            .run_command(CONFIGURE, &host.invocation(), None)
            .unwrap();
        assert!(message.is_some_and(|text| text.contains("Settings is open")));
        assert_eq!(host.opened_settings(), vec![None]);
        assert!(host::setting("enabled").is_none());
        assert_eq!(
            RainbowYamlKeys
                .syntax_decorations(&request(&fixtures::root()))
                .len(),
            2
        );
        assert!(matches!(
            plugin.run_command("missing", &host.invocation(), None),
            Err(Error::NotFound(_))
        ));
    }

    #[test]
    fn a_cyclic_snapshot_is_handled_without_a_trap() {
        let _host = MockHost::install();
        let source = "ab";
        let node = |name: &str, parent: Option<u32>| SyntaxNode {
            name: name.into(),
            range: range_of(source, 0, 1),
            parent,
        };
        let request = SyntaxDecorationRequest {
            document: SyntaxDocument {
                path: "a.yaml".into(),
                language: "yaml".into(),
                version: 1,
            },
            ranges: vec![range_of(source, 0, 2)],
            nodes: vec![
                node("Key", Some(1)),
                node("Literal", Some(0)),
                node("Pair", Some(0)),
            ],
        };
        assert!(RainbowYamlKeys.syntax_decorations(&request).is_empty());
    }
}
