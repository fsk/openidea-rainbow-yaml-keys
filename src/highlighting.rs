//! YAML mapping-key colours from a host syntax snapshot.
//!
//! The rules follow OpenIDE's `rainbowYamlKeys.ts` (commit
//! `c3aa38a78789a4ad501b4c23f3efc246ddd5dd13`). A key is a `Literal` or
//! `QuotedLiteral` whose parent node is `Key`. Depth counts `BlockMapping`
//! and `FlowMapping` ancestors, then subtracts one, so a root key is depth 0.
//! Sequences, documents, anchors and tags do not add a level.
//!
//! The snapshot may be partial. `parent == None` is a real root only for
//! `Document` and `Stream`. Any other missing ancestor makes that key's depth
//! unknown, and the key is left uncoloured.

use openidea_plugin::Range;
use openidea_plugin::syntax_decorations::{SyntaxMark, SyntaxNode};

pub const MIN_COLOR_COUNT: u32 = 2;
pub const MAX_COLOR_COUNT: u32 = 15;
pub const DEFAULT_COLOR_COUNT: u32 = 15;
pub const DEFAULT_ENABLED: bool = true;

/// Pastel rainbow, dark then light, without a leading `#`. Order is the depth order.
pub const PASTEL: [(&str, &str); 15] = [
    ("80CBC4", "23766F"),
    ("F0A6CA", "A13C76"),
    ("B5D99C", "49752C"),
    ("C4A7E7", "8053A5"),
    ("E8DF8A", "807018"),
    ("91B9F5", "3565A7"),
    ("ED929B", "B14450"),
    ("A2E4C2", "287B56"),
    ("DDA0DD", "964896"),
    ("C5D486", "66751D"),
    ("A0A6E8", "5159A4"),
    ("E6B1B9", "A45065"),
    ("9DDEED", "24788E"),
    ("D8C0F0", "8156A0"),
    ("A1C4A5", "467450"),
];

/// Same caps the host enforces before it calls a plugin.
const MAX_NODES: usize = 8_192;
const MAX_RANGES: usize = 32;
const MAX_MARKS: usize = 10_000;

const SCALAR_KEY: [&str; 2] = ["Literal", "QuotedLiteral"];
const MAPPING: [&str; 2] = ["BlockMapping", "FlowMapping"];
const COMPLETE_ROOT: [&str; 2] = ["Document", "Stream"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ancestor {
    mappings: u32,
    reliable: bool,
}

/// `#rrggbb` for the dark theme, then `#rrggbb` for the light theme.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Swatch {
    pub dark: String,
    pub light: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PaintedKey {
    pub range: Range,
    pub depth: u32,
    pub color: Swatch,
}

/// `None`, a non-finite value, or a value outside 2–15 becomes the nearest
/// allowed count. The default is 15. A finite value the user chose, including
/// 2–5 from the earlier five-colour setting, is kept.
pub(crate) fn normalize_color_count(value: Option<f64>) -> u32 {
    let Some(value) = value.filter(|value| value.is_finite()) else {
        return DEFAULT_COLOR_COUNT;
    };
    let rounded = value.round();
    if !rounded.is_finite() {
        return DEFAULT_COLOR_COUNT;
    }
    let whole = rounded as i64;
    whole.clamp(MIN_COLOR_COUNT as i64, MAX_COLOR_COUNT as i64) as u32
}

/// Pastel slot `index`, 0-based. Colours are `#rrggbb`.
pub(crate) fn swatch(index: u32) -> Swatch {
    let (dark, light) = PASTEL[index as usize % PASTEL.len()];
    Swatch {
        dark: format!("#{dark}").to_ascii_lowercase(),
        light: format!("#{light}").to_ascii_lowercase(),
    }
}

/// Six hex digits, optional leading `#`. Anything else, including CSS, is refused.
pub(crate) fn parse_hex(value: &str) -> Option<String> {
    let hex = value.trim().strip_prefix('#').unwrap_or(value.trim());
    if hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

/// First `colors` swatches. A missing or invalid entry keeps that pastel default.
pub(crate) fn palette_tokens(colors: u32, dark: &[String], light: &[String]) -> Vec<Swatch> {
    let colors = normalize_color_count(Some(f64::from(colors))) as usize;
    (0..colors)
        .map(|index| {
            let fallback = swatch(index as u32);
            let dark = dark
                .get(index)
                .and_then(|value| parse_hex(value))
                .map(|hex| format!("#{hex}"))
                .unwrap_or(fallback.dark);
            let light = light
                .get(index)
                .and_then(|value| parse_hex(value))
                .map(|hex| format!("#{hex}"))
                .unwrap_or(fallback.light);
            Swatch { dark, light }
        })
        .collect()
}

pub(crate) fn highlight_with(
    nodes: &[SyntaxNode],
    ranges: &[Range],
    colors: u32,
    dark: &[String],
    light: &[String],
) -> Vec<SyntaxMark> {
    keys_with(nodes, ranges, colors, dark, light)
        .into_iter()
        .map(|key| SyntaxMark::colored(key.range, key.color.dark, key.color.light))
        .collect()
}

pub(crate) fn keys_with(
    nodes: &[SyntaxNode],
    ranges: &[Range],
    colors: u32,
    dark: &[String],
    light: &[String],
) -> Vec<PaintedKey> {
    if nodes.is_empty() || ranges.is_empty() || nodes.len() > MAX_NODES || ranges.len() > MAX_RANGES
    {
        return Vec::new();
    }
    let colors = normalize_color_count(Some(f64::from(colors)));
    let palette = palette_tokens(colors, dark, light);
    let ancestors = ancestors_of(nodes);
    let children = children_of(nodes);
    let mut painted = Vec::new();
    for (index, node) in nodes.iter().enumerate() {
        if node.name != "Key" {
            continue;
        }
        let Some(child_index) = first_child(nodes, &children, index) else {
            continue;
        };
        let child = &nodes[child_index];
        if !SCALAR_KEY.contains(&child.name.as_str()) || child.range.start >= child.range.end {
            continue;
        }
        if !ranges.iter().any(|range| overlaps(child.range, *range)) {
            continue;
        }
        let Some(parent) = node.parent else {
            continue;
        };
        let Some(ancestor) = ancestors.get(parent as usize) else {
            continue;
        };
        if !ancestor.reliable || ancestor.mappings == 0 {
            continue;
        }
        let depth = ancestor.mappings - 1;
        painted.push(PaintedKey {
            range: child.range,
            depth,
            color: palette[(depth % colors) as usize].clone(),
        });
    }
    painted.sort_by(|a, b| a.range.cmp(&b.range).then(a.color.cmp(&b.color)));
    painted.truncate(MAX_MARKS);
    painted
}

fn overlaps(a: Range, b: Range) -> bool {
    a.start < b.end && b.start < a.end
}

fn children_of(nodes: &[SyntaxNode]) -> Vec<Vec<usize>> {
    let mut children = vec![Vec::new(); nodes.len()];
    for (index, node) in nodes.iter().enumerate() {
        let Some(parent) = node.parent else {
            continue;
        };
        let parent = parent as usize;
        if parent < nodes.len() && parent != index {
            children[parent].push(index);
        }
    }
    children
}

fn first_child(nodes: &[SyntaxNode], children: &[Vec<usize>], index: usize) -> Option<usize> {
    children
        .get(index)?
        .iter()
        .copied()
        .min_by(|&left, &right| {
            nodes[left]
                .range
                .cmp(&nodes[right].range)
                .then(left.cmp(&right))
        })
}

/// Inclusive mapping count from each node up to a known root, computed once.
/// The walk is a heap stack, so a deep tree does not grow the call stack.
fn ancestors_of(nodes: &[SyntaxNode]) -> Vec<Ancestor> {
    let mut state = vec![0u8; nodes.len()];
    let mut info = vec![
        Ancestor {
            mappings: 0,
            reliable: false
        };
        nodes.len()
    ];
    for start in 0..nodes.len() {
        if state[start] != 0 {
            continue;
        }
        let mut stack = vec![start];
        while let Some(index) = stack.pop() {
            if state[index] == 2 {
                continue;
            }
            match nodes[index].parent {
                None => {
                    info[index] = Ancestor {
                        mappings: u32::from(MAPPING.contains(&nodes[index].name.as_str())),
                        reliable: COMPLETE_ROOT.contains(&nodes[index].name.as_str()),
                    };
                    state[index] = 2;
                }
                Some(parent) => {
                    let parent = parent as usize;
                    if parent >= nodes.len() || parent == index {
                        state[index] = 2;
                        continue;
                    }
                    if state[parent] == 0 {
                        state[index] = 1;
                        stack.push(index);
                        stack.push(parent);
                        continue;
                    }
                    if state[parent] == 1 {
                        state[index] = 2;
                        continue;
                    }
                    let extra = u32::from(MAPPING.contains(&nodes[index].name.as_str()));
                    info[index] = Ancestor {
                        mappings: info[parent].mappings.saturating_add(extra),
                        reliable: info[parent].reliable,
                    };
                    state[index] = 2;
                }
            }
        }
    }
    info
}

#[cfg(test)]
pub mod fixtures;

#[cfg(test)]
mod tests {
    fn keys(nodes: &[SyntaxNode], ranges: &[Range], colors: u32) -> Vec<PaintedKey> {
        keys_with(nodes, ranges, colors, &[], &[])
    }

    fn c(slot: u32) -> Swatch {
        swatch(slot - 1)
    }

    use super::fixtures::{Sample, range_of};
    use super::*;
    use openidea_plugin::Position;

    fn utf16_len(source: &str) -> u32 {
        source.chars().map(|ch| ch.len_utf16() as u32).sum()
    }

    fn slice(source: &str, range: Range) -> String {
        let mut line = 0u32;
        let mut character = 0u32;
        let mut out = String::new();
        for ch in source.chars() {
            let pos = Position::new(line, character);
            if pos >= range.end {
                break;
            }
            if pos >= range.start {
                out.push(ch);
            }
            if ch == '\n' {
                line += 1;
                character = 0;
            } else {
                character += ch.len_utf16() as u32;
            }
        }
        out
    }

    fn whole(sample: &Sample) -> Range {
        range_of(sample.source, 0, utf16_len(sample.source))
    }

    fn marked(sample: &Sample, colors: u32) -> Vec<(String, u32, Swatch)> {
        keys(&sample.nodes, &[whole(sample)], colors)
            .into_iter()
            .map(|key| (slice(sample.source, key.range), key.depth, key.color))
            .collect()
    }

    fn tokens(colors: u32) -> Vec<Swatch> {
        marked(&fixtures::eight(), colors)
            .into_iter()
            .map(|(_, _, token)| token)
            .collect()
    }

    #[test]
    fn normalizes_the_palette_length() {
        assert_eq!(normalize_color_count(None), 15);
        assert_eq!(normalize_color_count(Some(f64::NAN)), 15);
        assert_eq!(normalize_color_count(Some(f64::INFINITY)), 15);
        assert_eq!(normalize_color_count(Some(15.0)), 15);
        assert_eq!(normalize_color_count(Some(5.0)), 5);
        assert_eq!(normalize_color_count(Some(1.0)), 2);
        assert_eq!(normalize_color_count(Some(-4.0)), 2);
        assert_eq!(normalize_color_count(Some(9.0)), 9);
        assert_eq!(normalize_color_count(Some(16.0)), 15);
        assert_eq!(normalize_color_count(Some(2.4)), 2);
        assert_eq!(normalize_color_count(Some(2.6)), 3);
        assert_eq!(normalize_color_count(Some(2.5)), 3);
    }

    #[test]
    fn an_empty_snapshot_and_an_empty_request_paint_nothing() {
        let sample = fixtures::empty();
        assert!(marked(&sample, 5).is_empty());
        assert!(keys(&sample.nodes, &[], 5).is_empty());
        assert!(keys(&[], &[whole(&sample)], 5).is_empty());
    }

    #[test]
    fn root_keys_share_depth_zero_and_parent_zero_is_a_real_parent() {
        let sample = fixtures::root();
        assert_eq!(sample.nodes[1].parent, Some(0));
        assert!(sample.nodes[0].parent.is_some_and(|parent| parent > 0));
        assert_eq!(
            marked(&sample, 5),
            vec![("spring".into(), 0, c(1)), ("server".into(), 0, c(1)),]
        );
        let spring = keys(&sample.nodes, &[whole(&sample)], 5)[0].range;
        assert_eq!(slice(sample.source, spring), "spring");
        assert_eq!(
            &sample.source[spring.end.character as usize..],
            ": test\nserver: test\n"
        );
    }

    #[test]
    fn nested_mappings_keep_siblings_on_one_colour() {
        assert_eq!(
            marked(&fixtures::nested(), 5),
            vec![
                ("spring".into(), 0, c(1)),
                ("datasource".into(), 1, c(2)),
                ("url".into(), 2, c(3)),
                ("username".into(), 2, c(3)),
                ("server".into(), 0, c(1)),
                ("port".into(), 1, c(2)),
            ]
        );
    }

    #[test]
    fn the_same_name_at_another_depth_uses_another_colour() {
        assert_eq!(
            marked(&fixtures::same_name(), 5),
            vec![
                ("name".into(), 0, c(1)),
                ("server".into(), 0, c(1)),
                ("name".into(), 1, c(2)),
            ]
        );
    }

    #[test]
    fn palettes_from_two_through_five_cycle_and_out_of_range_counts_clamp() {
        let level = |n: u32| swatch(n - 1);
        assert_eq!(tokens(2), [1, 2, 1, 2, 1, 2, 1, 2].map(level));
        assert_eq!(tokens(3), [1, 2, 3, 1, 2, 3, 1, 2].map(level));
        assert_eq!(tokens(4), [1, 2, 3, 4, 1, 2, 3, 4].map(level));
        assert_eq!(tokens(5), [1, 2, 3, 4, 5, 1, 2, 3].map(level));
        assert_eq!(tokens(9), [1, 2, 3, 4, 5, 6, 7, 8].map(level));
        assert_eq!(tokens(15), [1, 2, 3, 4, 5, 6, 7, 8].map(level));
        assert_eq!(tokens(1), tokens(2));
        assert_eq!(tokens(16), tokens(15));
        assert_eq!(
            marked(&fixtures::eight(), 5)
                .into_iter()
                .map(|(_, depth, _)| depth)
                .collect::<Vec<_>>(),
            vec![0, 1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn sequences_do_not_add_a_mapping_level() {
        assert_eq!(
            marked(&fixtures::sequence(), 5),
            vec![
                ("services".into(), 0, c(1)),
                ("name".into(), 1, c(2)),
                ("port".into(), 1, c(2)),
                ("name".into(), 1, c(2)),
                ("port".into(), 1, c(2)),
            ]
        );
        assert_eq!(
            marked(&fixtures::sequence_scalars(), 5),
            vec![("services".into(), 0, c(1))]
        );
    }

    #[test]
    fn flow_mappings_and_mixed_block_flow_nesting_count() {
        assert_eq!(
            marked(&fixtures::flow(), 5),
            vec![
                ("server".into(), 0, c(1)),
                ("host".into(), 1, c(2)),
                ("config".into(), 1, c(2)),
                ("port".into(), 2, c(3)),
            ]
        );
        assert_eq!(
            marked(&fixtures::mixed(), 5),
            vec![
                ("server".into(), 0, c(1)),
                ("config".into(), 1, c(2)),
                ("port".into(), 2, c(3)),
                ("inner".into(), 2, c(3)),
                ("host".into(), 3, c(4)),
            ]
        );
    }

    #[test]
    fn quoted_keys_include_the_quotes_and_a_newline_inside_a_flow_key() {
        assert_eq!(
            marked(&fixtures::quoted(), 5),
            vec![
                ("\"server-name\"".into(), 0, c(1)),
                ("'server-port'".into(), 0, c(1)),
                ("\"\"".into(), 0, c(1)),
            ]
        );
        assert_eq!(
            marked(&fixtures::flow_quote(), 5),
            vec![("\"multi\n  line\"".into(), 0, c(1))]
        );
    }

    #[test]
    fn complex_keys_colour_only_scalar_literals() {
        let sample = fixtures::explicit();
        let painted = keys(&sample.nodes, &[whole(&sample)], 5);
        assert_eq!(slice(sample.source, painted[0].range), "explicit");
        assert!(sample.source.starts_with("? "));
        assert_eq!(
            marked(&fixtures::complex(), 5),
            vec![("explicit".into(), 0, c(1)), ("x".into(), 1, c(2))]
        );
    }

    #[test]
    fn comments_values_anchors_aliases_and_tags_stay_uncoloured() {
        assert_eq!(
            marked(&fixtures::comments(), 5),
            vec![("server".into(), 0, c(1)), ("port".into(), 1, c(2))]
        );
        assert!(
            marked(&fixtures::comments(), 5)
                .iter()
                .all(|(text, _, _)| !text.contains("fake"))
        );
        assert_eq!(
            marked(&fixtures::block_scalar(), 5),
            vec![
                ("description".into(), 0, c(1)),
                ("server".into(), 0, c(1)),
                ("port".into(), 1, c(2)),
            ]
        );
        assert_eq!(
            marked(&fixtures::block_quote(), 5),
            vec![("server".into(), 0, c(1))]
        );
        assert_eq!(
            marked(&fixtures::merge(), 5),
            vec![
                ("defaults".into(), 0, c(1)),
                ("timeout".into(), 1, c(2)),
                ("service".into(), 0, c(1)),
                ("<<".into(), 1, c(2)),
                ("name".into(), 1, c(2)),
            ]
        );
        assert!(marked(&fixtures::anchored_key(), 5).is_empty());
        assert!(marked(&fixtures::tag_key(), 5).is_empty());
        assert_eq!(
            marked(&fixtures::tag_value(), 5),
            vec![("server".into(), 0, c(1))]
        );
        assert_eq!(
            marked(&fixtures::anchor_value(), 5),
            vec![("server".into(), 0, c(1))]
        );
        assert_eq!(
            marked(&fixtures::tag_nested(), 5),
            vec![("service".into(), 0, c(1))]
        );
    }

    #[test]
    fn each_document_restarts_depth_and_unfinished_or_margin_keys_remain() {
        assert_eq!(
            marked(&fixtures::docs(), 5),
            vec![
                ("spring".into(), 0, c(1)),
                ("name".into(), 1, c(2)),
                ("server".into(), 0, c(1)),
                ("name".into(), 1, c(2)),
            ]
        );
        assert_eq!(
            marked(&fixtures::unfinished(), 5),
            vec![
                ("spring".into(), 0, c(1)),
                ("datasource".into(), 1, c(2)),
                ("url".into(), 2, c(3)),
            ]
        );
        assert_eq!(
            marked(&fixtures::margin(), 5),
            vec![("server".into(), 0, c(1)), ("port".into(), 0, c(1))]
        );
    }

    #[test]
    fn recovered_keys_beside_errors_keep_their_parsed_text() {
        assert!(marked(&fixtures::unclosed_only(), 5).is_empty());
        assert_eq!(
            marked(&fixtures::unclosed_after(), 5),
            vec![
                ("\"server\"".into(), 0, c(1)),
                ("\"port\nname: x\n".into(), 0, c(1)),
            ]
        );
        assert_eq!(
            marked(&fixtures::error_flow(), 5),
            vec![
                ("server".into(), 0, c(1)),
                ("port".into(), 1, c(2)),
                ("2\nname".into(), 1, c(2)),
            ]
        );
        assert_eq!(
            marked(&fixtures::error_seq(), 5),
            vec![("server".into(), 0, c(1)), ("2\nport".into(), 1, c(2))]
        );
    }

    #[test]
    fn utf16_columns_cover_a_non_bmp_key() {
        let sample = fixtures::emoji();
        let painted = keys(&sample.nodes, &[whole(&sample)], 5);
        assert_eq!(painted.len(), 1);
        assert_eq!(painted[0].range.start, Position::new(0, 0));
        assert_eq!(painted[0].range.end, Position::new(0, 5));
        assert_eq!(slice(sample.source, painted[0].range), "😀key");
        assert_ne!(painted[0].range.end.character, "😀key".len() as u32);
    }

    #[test]
    fn requested_ranges_keep_an_overlapping_key_whole_and_drop_the_rest() {
        let sample = fixtures::nested();
        let url = range_of(sample.source, 26, 29);
        assert_eq!(
            keys(&sample.nodes, &[url], 5)
                .into_iter()
                .map(|key| slice(sample.source, key.range))
                .collect::<Vec<_>>(),
            vec!["url"]
        );
        // Offsets 6..10 are the colon and indentation between `spring` and `datasource`.
        let between = range_of(sample.source, 6, 10);
        assert!(keys(&sample.nodes, &[between], 5).is_empty());
        let sticky = [
            range_of(sample.source, 0, 6),
            range_of(sample.source, 45, 53),
        ];
        assert_eq!(
            keys(&sample.nodes, &sticky, 5)
                .into_iter()
                .map(|key| slice(sample.source, key.range))
                .collect::<Vec<_>>(),
            vec!["spring", "username"]
        );
    }

    #[test]
    fn marks_follow_source_order_when_the_snapshot_does_not() {
        let source = "a b";
        let node = |name: &str, from: u32, to: u32, parent: Option<u32>| SyntaxNode {
            name: name.into(),
            range: range_of(source, from, to),
            parent,
        };
        let nodes = vec![
            node("Key", 2, 3, Some(2)),
            node("Literal", 2, 3, Some(0)),
            node("Pair", 2, 3, Some(3)),
            node("BlockMapping", 0, 3, Some(4)),
            node("Document", 0, 3, Some(5)),
            node("Stream", 0, 3, None),
            node("Key", 0, 1, Some(8)),
            node("Literal", 0, 1, Some(6)),
            node("Pair", 0, 1, Some(3)),
        ];
        let painted = keys(&nodes, &[range_of(source, 0, 3)], 5);
        assert_eq!(
            painted
                .into_iter()
                .map(|key| slice(source, key.range))
                .collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn a_missing_or_truncated_ancestor_skips_only_the_uncertain_keys() {
        let mut dropped_inner = fixtures::nested();
        dropped_inner.nodes[12].parent = None;
        assert_eq!(
            marked(&dropped_inner, 5)
                .into_iter()
                .map(|(text, _, _)| text)
                .collect::<Vec<_>>(),
            vec!["spring", "datasource", "server", "port"]
        );

        let mut dropped_stream = fixtures::nested();
        dropped_stream.nodes[4].parent = None;
        assert_eq!(marked(&dropped_stream, 5), marked(&fixtures::nested(), 5));

        let mut dropped_document = fixtures::nested();
        dropped_document.nodes[3].parent = None;
        assert!(marked(&dropped_document, 5).is_empty());
    }

    #[test]
    fn an_invalid_parent_or_a_cycle_does_not_panic_and_skips_that_key() {
        let mut invalid = fixtures::root();
        invalid.nodes[3].parent = Some(10_000);
        assert!(marked(&invalid, 5).is_empty());

        let source = "a b";
        let node = |name: &str, from: u32, to: u32, parent: Option<u32>| SyntaxNode {
            name: name.into(),
            range: range_of(source, from, to),
            parent,
        };
        let nodes = vec![
            node("Key", 0, 1, Some(2)),
            node("Literal", 0, 1, Some(0)),
            node("Pair", 0, 1, Some(3)),
            node("BlockMapping", 0, 1, Some(2)),
            node("Document", 0, 3, Some(5)),
            node("Stream", 0, 3, None),
            node("Key", 2, 3, Some(8)),
            node("Literal", 2, 3, Some(6)),
            node("Pair", 2, 3, Some(9)),
            node("BlockMapping", 2, 3, Some(4)),
        ];
        let painted = keys(&nodes, &[range_of(source, 0, 3)], 5);
        assert_eq!(
            painted
                .into_iter()
                .map(|key| slice(source, key.range))
                .collect::<Vec<_>>(),
            vec!["b"]
        );
    }

    #[test]
    fn deep_nesting_stays_on_the_heap_and_cycles_the_palette() {
        let levels = 5_000u32;
        let source = "k";
        let document = 3 + levels as usize;
        let stream = document + 1;
        let mut nodes = Vec::with_capacity(stream + 1);
        let key = |name: &str, parent: Option<u32>| SyntaxNode {
            name: name.into(),
            range: range_of(source, 0, 1),
            parent,
        };
        nodes.push(key("Key", Some(2)));
        nodes.push(key("Literal", Some(0)));
        nodes.push(key("Pair", Some(3)));
        for index in 0..levels {
            let parent = if index + 1 == levels {
                document as u32
            } else {
                4 + index
            };
            nodes.push(key("BlockMapping", Some(parent)));
        }
        nodes.push(key("Document", Some(stream as u32)));
        nodes.push(key("Stream", None));
        let painted = keys(&nodes, &[range_of(source, 0, 1)], 5);
        assert_eq!(painted.len(), 1);
        assert_eq!(painted[0].depth, levels - 1);
        assert_eq!(painted[0].color, swatch(4));
    }

    fn chain(levels: u32) -> Vec<SyntaxNode> {
        let source = "k";
        let document = 3 + levels as usize;
        let stream = document + 1;
        let mut nodes = Vec::with_capacity(stream + 1);
        let key = |name: &str, parent: Option<u32>| SyntaxNode {
            name: name.into(),
            range: range_of(source, 0, 1),
            parent,
        };
        nodes.push(key("Key", Some(2)));
        nodes.push(key("Literal", Some(0)));
        nodes.push(key("Pair", Some(3)));
        for index in 0..levels {
            let parent = if index + 1 == levels {
                document as u32
            } else {
                4 + index
            };
            nodes.push(key("BlockMapping", Some(parent)));
        }
        nodes.push(key("Document", Some(stream as u32)));
        nodes.push(key("Stream", None));
        nodes
    }

    fn token_at(depth: u32, colors: u32) -> Swatch {
        keys(&chain(depth + 1), &[range_of("k", 0, 1)], colors)
            .pop()
            .unwrap()
            .color
    }

    #[test]
    fn the_default_palette_has_fifteen_distinct_colours_and_cycles() {
        let tokens: Vec<_> = (0..15).map(swatch).collect();
        assert_eq!(tokens.len(), 15);
        assert_eq!(
            tokens
                .iter()
                .collect::<std::collections::BTreeSet<_>>()
                .len(),
            15
        );
        assert!(tokens.iter().all(|color| {
            color.dark.starts_with('#')
                && color.light.starts_with('#')
                && !color.dark.contains("fg:")
        }));
        assert_eq!(token_at(0, 15), swatch(0));
        assert_eq!(token_at(14, 15), swatch(14));
        assert_eq!(token_at(15, 15), swatch(0));
        assert_eq!(token_at(30, 15), swatch(0));
        for colors in 2..=15 {
            assert_eq!(token_at(0, colors), swatch(0));
            assert_eq!(token_at(colors - 1, colors), swatch(colors - 1));
            assert_eq!(token_at(colors, colors), swatch(0));
        }
    }

    #[test]
    fn an_invalid_or_missing_custom_colour_keeps_that_pastel_default() {
        let dark = vec![
            "#112233".into(),
            "orange".into(),
            "".into(),
            "rgb(1,2,3)".into(),
            "#80CBC4;color:red".into(),
        ];
        let light = vec!["445566".into()];
        let tokens = palette_tokens(5, &dark, &light);
        assert_eq!(
            tokens[0],
            Swatch {
                dark: "#112233".into(),
                light: "#445566".into(),
            }
        );
        assert_eq!(tokens[1], swatch(1));
        assert_eq!(tokens[2], swatch(2));
        assert_eq!(tokens[3], swatch(3));
        assert_eq!(tokens[4], swatch(4));
        assert_eq!(
            palette_tokens(15, &[], &[]),
            (0..15).map(swatch).collect::<Vec<_>>()
        );
        assert!(parse_hex("#80cbc4") == Some("80cbc4".into()));
        assert!(parse_hex("url(http://evil)").is_none());
        assert!(parse_hex("#80CBC4AA").is_none());
    }

    #[test]
    fn a_snapshot_past_the_host_limits_is_left_alone() {
        let node = SyntaxNode {
            name: "Stream".into(),
            range: range_of("a", 0, 1),
            parent: None,
        };
        let nodes = vec![node; MAX_NODES + 1];
        assert!(keys(&nodes, &[range_of("a", 0, 1)], 5).is_empty());
        let ranges = vec![range_of("a", 0, 1); MAX_RANGES + 1];
        assert!(keys(&fixtures::root().nodes, &ranges, 5).is_empty());
    }
}
