//! Lezer trees captured from the YAML grammar OpenIDE ships (`@codemirror/lang-yaml` 6.1.3).
//! Offsets are UTF-16, which is what that parser and the syntax-decoration snapshot use.
//! Parent indexes point into this list after the host's position sort, so a parent may
//! come after its child.

use openidea_plugin::syntax_decorations::SyntaxNode;
use openidea_plugin::{Position, Range};

pub struct Sample {
    pub source: &'static str,
    pub nodes: Vec<SyntaxNode>,
}

pub fn parsed(source: &'static str, raw: &[(&str, u32, u32, Option<u32>)]) -> Sample {
    Sample {
        source,
        nodes: raw
            .iter()
            .map(|(name, from, to, parent)| SyntaxNode {
                name: (*name).to_owned(),
                range: range_of(source, *from, *to),
                parent: *parent,
            })
            .collect(),
    }
}

pub fn range_of(source: &str, from: u32, to: u32) -> Range {
    Range::new(pos_of(source, from), pos_of(source, to))
}

pub fn pos_of(source: &str, offset: u32) -> Position {
    let mut line = 0u32;
    let mut character = 0u32;
    let mut seen = 0u32;
    for ch in source.chars() {
        if seen >= offset {
            break;
        }
        let width = ch.len_utf16() as u32;
        if ch == '\n' {
            line += 1;
            character = 0;
        } else {
            character += width;
        }
        seen += width;
    }
    Position::new(line, character)
}

pub fn empty() -> Sample {
    parsed("", &[("Stream", 0, 0, None)])
}

pub fn root() -> Sample {
    parsed(
        "spring: test\nserver: test\n",
        &[
            ("Key", 0, 6, Some(2)),
            ("Literal", 0, 6, Some(0)),
            ("Pair", 0, 12, Some(3)),
            ("BlockMapping", 0, 25, Some(4)),
            ("Document", 0, 25, Some(5)),
            ("Stream", 0, 26, None),
            (":", 6, 7, Some(2)),
            ("Literal", 8, 12, Some(2)),
            ("Key", 13, 19, Some(10)),
            ("Literal", 13, 19, Some(8)),
            ("Pair", 13, 25, Some(3)),
            (":", 19, 20, Some(10)),
            ("Literal", 21, 25, Some(10)),
        ],
    )
}

pub fn nested() -> Sample {
    parsed(
        "spring:\n  datasource:\n    url: localhost\n    username: admin\nserver:\n  port: 8080\n",
        &[
            ("Key", 0, 6, Some(2)),
            ("Literal", 0, 6, Some(0)),
            ("Pair", 0, 60, Some(3)),
            ("BlockMapping", 0, 81, Some(4)),
            ("Document", 0, 81, Some(5)),
            ("Stream", 0, 82, None),
            (":", 6, 7, Some(2)),
            ("BlockMapping", 7, 60, Some(2)),
            ("Key", 10, 20, Some(10)),
            ("Literal", 10, 20, Some(8)),
            ("Pair", 10, 60, Some(7)),
            (":", 20, 21, Some(10)),
            ("BlockMapping", 21, 60, Some(10)),
            ("Key", 26, 29, Some(15)),
            ("Literal", 26, 29, Some(13)),
            ("Pair", 26, 40, Some(12)),
            (":", 29, 30, Some(15)),
            ("Literal", 31, 40, Some(15)),
            ("Key", 45, 53, Some(20)),
            ("Literal", 45, 53, Some(18)),
            ("Pair", 45, 60, Some(12)),
            (":", 53, 54, Some(20)),
            ("Literal", 55, 60, Some(20)),
            ("Key", 61, 67, Some(25)),
            ("Literal", 61, 67, Some(23)),
            ("Pair", 61, 81, Some(3)),
            (":", 67, 68, Some(25)),
            ("BlockMapping", 68, 81, Some(25)),
            ("Key", 71, 75, Some(30)),
            ("Literal", 71, 75, Some(28)),
            ("Pair", 71, 81, Some(27)),
            (":", 75, 76, Some(30)),
            ("Literal", 77, 81, Some(30)),
        ],
    )
}

pub fn same_name() -> Sample {
    parsed(
        "name: a\nserver:\n  name: b\n",
        &[
            ("Key", 0, 4, Some(2)),
            ("Literal", 0, 4, Some(0)),
            ("Pair", 0, 7, Some(3)),
            ("BlockMapping", 0, 25, Some(4)),
            ("Document", 0, 25, Some(5)),
            ("Stream", 0, 26, None),
            (":", 4, 5, Some(2)),
            ("Literal", 6, 7, Some(2)),
            ("Key", 8, 14, Some(10)),
            ("Literal", 8, 14, Some(8)),
            ("Pair", 8, 25, Some(3)),
            (":", 14, 15, Some(10)),
            ("BlockMapping", 15, 25, Some(10)),
            ("Key", 18, 22, Some(15)),
            ("Literal", 18, 22, Some(13)),
            ("Pair", 18, 25, Some(12)),
            (":", 22, 23, Some(15)),
            ("Literal", 24, 25, Some(15)),
        ],
    )
}

pub fn sequence() -> Sample {
    parsed(
        "services:\n  - name: api\n    port: 8080\n  - name: worker\n    port: 8081\n",
        &[
            ("Key", 0, 8, Some(4)),
            ("Literal", 0, 8, Some(0)),
            ("BlockMapping", 0, 70, Some(3)),
            ("Document", 0, 70, Some(5)),
            ("Pair", 0, 70, Some(2)),
            ("Stream", 0, 71, None),
            (":", 8, 9, Some(4)),
            ("-", 12, 13, Some(8)),
            ("BlockSequence", 12, 70, Some(4)),
            ("BlockMapping", 13, 38, Some(10)),
            ("Item", 13, 38, Some(8)),
            ("Key", 14, 18, Some(13)),
            ("Literal", 14, 18, Some(11)),
            ("Pair", 14, 23, Some(9)),
            (":", 18, 19, Some(13)),
            ("Literal", 20, 23, Some(13)),
            ("Key", 28, 32, Some(18)),
            ("Literal", 28, 32, Some(16)),
            ("Pair", 28, 38, Some(9)),
            (":", 32, 33, Some(18)),
            ("Literal", 34, 38, Some(18)),
            ("-", 41, 42, Some(8)),
            ("BlockMapping", 42, 70, Some(23)),
            ("Item", 42, 70, Some(8)),
            ("Key", 43, 47, Some(26)),
            ("Literal", 43, 47, Some(24)),
            ("Pair", 43, 55, Some(22)),
            (":", 47, 48, Some(26)),
            ("Literal", 49, 55, Some(26)),
            ("Key", 60, 64, Some(31)),
            ("Literal", 60, 64, Some(29)),
            ("Pair", 60, 70, Some(22)),
            (":", 64, 65, Some(31)),
            ("Literal", 66, 70, Some(31)),
        ],
    )
}

pub fn sequence_scalars() -> Sample {
    parsed(
        "services:\n  - one\n  - two\n",
        &[
            ("Key", 0, 8, Some(4)),
            ("Literal", 0, 8, Some(0)),
            ("BlockMapping", 0, 25, Some(3)),
            ("Document", 0, 25, Some(5)),
            ("Pair", 0, 25, Some(2)),
            ("Stream", 0, 26, None),
            (":", 8, 9, Some(4)),
            ("-", 12, 13, Some(8)),
            ("BlockSequence", 12, 25, Some(4)),
            ("Item", 14, 17, Some(8)),
            ("Literal", 14, 17, Some(9)),
            ("-", 20, 21, Some(8)),
            ("Item", 22, 25, Some(8)),
            ("Literal", 22, 25, Some(12)),
        ],
    )
}

pub fn flow() -> Sample {
    parsed(
        "server: {host: localhost, config: {port: 8080}}\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 47, Some(3)),
            ("Document", 0, 47, Some(5)),
            ("Pair", 0, 47, Some(2)),
            ("Stream", 0, 48, None),
            (":", 6, 7, Some(4)),
            ("{", 8, 9, Some(8)),
            ("FlowMapping", 8, 47, Some(4)),
            ("Key", 9, 13, Some(11)),
            ("Literal", 9, 13, Some(9)),
            ("Pair", 9, 24, Some(8)),
            (":", 13, 14, Some(11)),
            ("Literal", 15, 24, Some(11)),
            (",", 24, 25, Some(8)),
            ("Key", 26, 32, Some(17)),
            ("Literal", 26, 32, Some(15)),
            ("Pair", 26, 46, Some(8)),
            (":", 32, 33, Some(17)),
            ("{", 34, 35, Some(20)),
            ("FlowMapping", 34, 46, Some(17)),
            ("Key", 35, 39, Some(23)),
            ("Literal", 35, 39, Some(21)),
            ("Pair", 35, 45, Some(20)),
            (":", 39, 40, Some(23)),
            ("Literal", 41, 45, Some(23)),
            ("}", 45, 46, Some(20)),
            ("}", 46, 47, Some(8)),
        ],
    )
}

pub fn mixed() -> Sample {
    parsed(
        "server:\n  config: {port: 8080, inner: {host: localhost}}\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 56, Some(3)),
            ("Document", 0, 56, Some(5)),
            ("Pair", 0, 56, Some(2)),
            ("Stream", 0, 57, None),
            (":", 6, 7, Some(4)),
            ("BlockMapping", 7, 56, Some(4)),
            ("Key", 10, 16, Some(10)),
            ("Literal", 10, 16, Some(8)),
            ("Pair", 10, 56, Some(7)),
            (":", 16, 17, Some(10)),
            ("{", 18, 19, Some(13)),
            ("FlowMapping", 18, 56, Some(10)),
            ("Key", 19, 23, Some(16)),
            ("Literal", 19, 23, Some(14)),
            ("Pair", 19, 29, Some(13)),
            (":", 23, 24, Some(16)),
            ("Literal", 25, 29, Some(16)),
            (",", 29, 30, Some(13)),
            ("Key", 31, 36, Some(22)),
            ("Literal", 31, 36, Some(20)),
            ("Pair", 31, 55, Some(13)),
            (":", 36, 37, Some(22)),
            ("{", 38, 39, Some(25)),
            ("FlowMapping", 38, 55, Some(22)),
            ("Key", 39, 43, Some(28)),
            ("Literal", 39, 43, Some(26)),
            ("Pair", 39, 54, Some(25)),
            (":", 43, 44, Some(28)),
            ("Literal", 45, 54, Some(28)),
            ("}", 54, 55, Some(25)),
            ("}", 55, 56, Some(13)),
        ],
    )
}

pub fn quoted() -> Sample {
    parsed(
        "\"server-name\": localhost\n'server-port': 8080\n\"\": empty\n",
        &[
            ("Key", 0, 13, Some(2)),
            ("QuotedLiteral", 0, 13, Some(0)),
            ("Pair", 0, 24, Some(3)),
            ("BlockMapping", 0, 54, Some(4)),
            ("Document", 0, 54, Some(5)),
            ("Stream", 0, 55, None),
            (":", 13, 14, Some(2)),
            ("Literal", 15, 24, Some(2)),
            ("Key", 25, 38, Some(10)),
            ("QuotedLiteral", 25, 38, Some(8)),
            ("Pair", 25, 44, Some(3)),
            (":", 38, 39, Some(10)),
            ("Literal", 40, 44, Some(10)),
            ("Key", 45, 47, Some(15)),
            ("QuotedLiteral", 45, 47, Some(13)),
            ("Pair", 45, 54, Some(3)),
            (":", 47, 48, Some(15)),
            ("Literal", 49, 54, Some(15)),
        ],
    )
}

pub fn explicit() -> Sample {
    parsed(
        "? explicit\n: value\n",
        &[
            ("?", 0, 1, Some(1)),
            ("BlockMapping", 0, 18, Some(2)),
            ("Document", 0, 18, Some(3)),
            ("Stream", 0, 19, None),
            ("Key", 2, 10, Some(6)),
            ("Literal", 2, 10, Some(4)),
            ("Pair", 2, 18, Some(1)),
            (":", 11, 12, Some(6)),
            ("Literal", 13, 18, Some(6)),
        ],
    )
}

pub fn complex() -> Sample {
    parsed(
        "? explicit\n: value\n? [a, b]\n: pair\n? {x: 1}\n: mapped\n? |\n  multi\n: value\n",
        &[
            ("?", 0, 1, Some(1)),
            ("BlockMapping", 0, 72, Some(2)),
            ("Document", 0, 72, Some(3)),
            ("Stream", 0, 73, None),
            ("Key", 2, 10, Some(6)),
            ("Literal", 2, 10, Some(4)),
            ("Pair", 2, 18, Some(1)),
            (":", 11, 12, Some(6)),
            ("Literal", 13, 18, Some(6)),
            ("?", 19, 20, Some(1)),
            ("[", 21, 22, Some(11)),
            ("FlowSequence", 21, 27, Some(12)),
            ("Key", 21, 27, Some(13)),
            ("Pair", 21, 34, Some(1)),
            ("Item", 22, 23, Some(11)),
            ("Literal", 22, 23, Some(14)),
            (",", 23, 24, Some(11)),
            ("Item", 25, 26, Some(11)),
            ("Literal", 25, 26, Some(17)),
            ("]", 26, 27, Some(11)),
            (":", 28, 29, Some(13)),
            ("Literal", 30, 34, Some(13)),
            ("?", 35, 36, Some(1)),
            ("{", 37, 38, Some(24)),
            ("FlowMapping", 37, 43, Some(25)),
            ("Key", 37, 43, Some(26)),
            ("Pair", 37, 52, Some(1)),
            ("Key", 38, 39, Some(29)),
            ("Literal", 38, 39, Some(27)),
            ("Pair", 38, 42, Some(24)),
            (":", 39, 40, Some(29)),
            ("Literal", 41, 42, Some(29)),
            ("}", 42, 43, Some(24)),
            (":", 44, 45, Some(26)),
            ("Literal", 46, 52, Some(26)),
            ("?", 53, 54, Some(1)),
            ("BlockLiteralHeader", 55, 56, Some(37)),
            ("BlockLiteral", 55, 64, Some(38)),
            ("Key", 55, 64, Some(39)),
            ("Pair", 55, 72, Some(1)),
            ("BlockLiteralContent", 57, 64, Some(37)),
            (":", 65, 66, Some(39)),
            ("Literal", 67, 72, Some(39)),
        ],
    )
}

pub fn comments() -> Sample {
    parsed(
        "# fakeKey: fakeValue\nserver:\n  port: 8080 # comment\n",
        &[
            ("Comment", 0, 20, Some(1)),
            ("BlockMapping", 0, 41, Some(2)),
            ("Document", 0, 41, Some(3)),
            ("Stream", 0, 52, None),
            ("Key", 21, 27, Some(6)),
            ("Literal", 21, 27, Some(4)),
            ("Pair", 21, 41, Some(1)),
            (":", 27, 28, Some(6)),
            ("BlockMapping", 28, 41, Some(6)),
            ("Key", 31, 35, Some(11)),
            ("Literal", 31, 35, Some(9)),
            ("Pair", 31, 41, Some(8)),
            (":", 35, 36, Some(11)),
            ("Literal", 37, 41, Some(11)),
            ("Comment", 42, 51, Some(3)),
        ],
    )
}

pub fn block_scalar() -> Sample {
    parsed(
        "description: |\n  fakeKey: fakeValue\n  anotherKey: anotherValue\nserver:\n  port: 8080\n",
        &[
            ("Key", 0, 11, Some(2)),
            ("Literal", 0, 11, Some(0)),
            ("Pair", 0, 62, Some(3)),
            ("BlockMapping", 0, 83, Some(4)),
            ("Document", 0, 83, Some(5)),
            ("Stream", 0, 84, None),
            (":", 11, 12, Some(2)),
            ("BlockLiteralHeader", 13, 14, Some(8)),
            ("BlockLiteral", 13, 62, Some(2)),
            ("BlockLiteralContent", 15, 62, Some(8)),
            ("Key", 63, 69, Some(12)),
            ("Literal", 63, 69, Some(10)),
            ("Pair", 63, 83, Some(3)),
            (":", 69, 70, Some(12)),
            ("BlockMapping", 70, 83, Some(12)),
            ("Key", 73, 77, Some(17)),
            ("Literal", 73, 77, Some(15)),
            ("Pair", 73, 83, Some(14)),
            (":", 77, 78, Some(17)),
            ("Literal", 79, 83, Some(17)),
        ],
    )
}

pub fn docs() -> Sample {
    parsed(
        "---\nspring:\n  name: first\n---\nserver:\n  name: second\n",
        &[
            ("DirectiveEnd", 0, 3, Some(1)),
            ("Document", 0, 25, Some(2)),
            ("Stream", 0, 53, None),
            ("BlockMapping", 3, 25, Some(1)),
            ("Key", 4, 10, Some(6)),
            ("Literal", 4, 10, Some(4)),
            ("Pair", 4, 25, Some(3)),
            (":", 10, 11, Some(6)),
            ("BlockMapping", 11, 25, Some(6)),
            ("Key", 14, 18, Some(11)),
            ("Literal", 14, 18, Some(9)),
            ("Pair", 14, 25, Some(8)),
            (":", 18, 19, Some(11)),
            ("Literal", 20, 25, Some(11)),
            ("DirectiveEnd", 26, 29, Some(15)),
            ("Document", 26, 52, Some(2)),
            ("BlockMapping", 29, 52, Some(15)),
            ("Key", 30, 36, Some(19)),
            ("Literal", 30, 36, Some(17)),
            ("Pair", 30, 52, Some(16)),
            (":", 36, 37, Some(19)),
            ("BlockMapping", 37, 52, Some(19)),
            ("Key", 40, 44, Some(24)),
            ("Literal", 40, 44, Some(22)),
            ("Pair", 40, 52, Some(21)),
            (":", 44, 45, Some(24)),
            ("Literal", 46, 52, Some(24)),
        ],
    )
}

pub fn merge() -> Sample {
    parsed(
        "defaults: &defaults\n  timeout: 1000\nservice:\n  <<: *defaults\n  name: api\n",
        &[
            ("Key", 0, 8, Some(2)),
            ("Literal", 0, 8, Some(0)),
            ("Pair", 0, 35, Some(3)),
            ("BlockMapping", 0, 72, Some(4)),
            ("Document", 0, 72, Some(5)),
            ("Stream", 0, 73, None),
            (":", 8, 9, Some(2)),
            ("Anchor", 10, 19, Some(8)),
            ("Anchored", 10, 35, Some(2)),
            ("BlockMapping", 19, 35, Some(8)),
            ("Key", 22, 29, Some(12)),
            ("Literal", 22, 29, Some(10)),
            ("Pair", 22, 35, Some(9)),
            (":", 29, 30, Some(12)),
            ("Literal", 31, 35, Some(12)),
            ("Key", 36, 43, Some(17)),
            ("Literal", 36, 43, Some(15)),
            ("Pair", 36, 72, Some(3)),
            (":", 43, 44, Some(17)),
            ("BlockMapping", 44, 72, Some(17)),
            ("Key", 47, 49, Some(22)),
            ("Literal", 47, 49, Some(20)),
            ("Pair", 47, 60, Some(19)),
            (":", 49, 50, Some(22)),
            ("Alias", 51, 60, Some(22)),
            ("Key", 63, 67, Some(27)),
            ("Literal", 63, 67, Some(25)),
            ("Pair", 63, 72, Some(19)),
            (":", 67, 68, Some(27)),
            ("Literal", 69, 72, Some(27)),
        ],
    )
}

pub fn anchored_key() -> Sample {
    parsed(
        "&id server: localhost\n",
        &[
            ("Anchor", 0, 3, Some(1)),
            ("Anchored", 0, 10, Some(2)),
            ("Key", 0, 10, Some(5)),
            ("BlockMapping", 0, 21, Some(4)),
            ("Document", 0, 21, Some(6)),
            ("Pair", 0, 21, Some(3)),
            ("Stream", 0, 22, None),
            ("Literal", 4, 10, Some(1)),
            (":", 10, 11, Some(5)),
            ("Literal", 12, 21, Some(5)),
        ],
    )
}

pub fn tag_key() -> Sample {
    parsed(
        "!!str server: localhost\n",
        &[
            ("Tag", 0, 5, Some(2)),
            ("Key", 0, 12, Some(5)),
            ("Tagged", 0, 12, Some(1)),
            ("BlockMapping", 0, 23, Some(4)),
            ("Document", 0, 23, Some(6)),
            ("Pair", 0, 23, Some(3)),
            ("Stream", 0, 24, None),
            ("Literal", 6, 12, Some(2)),
            (":", 12, 13, Some(5)),
            ("Literal", 14, 23, Some(5)),
        ],
    )
}

pub fn tag_value() -> Sample {
    parsed(
        "server: !!str localhost\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 23, Some(3)),
            ("Document", 0, 23, Some(5)),
            ("Pair", 0, 23, Some(2)),
            ("Stream", 0, 24, None),
            (":", 6, 7, Some(4)),
            ("Tag", 8, 13, Some(8)),
            ("Tagged", 8, 23, Some(4)),
            ("Literal", 14, 23, Some(8)),
        ],
    )
}

pub fn anchor_value() -> Sample {
    parsed(
        "server: &id localhost\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 21, Some(3)),
            ("Document", 0, 21, Some(5)),
            ("Pair", 0, 21, Some(2)),
            ("Stream", 0, 22, None),
            (":", 6, 7, Some(4)),
            ("Anchor", 8, 11, Some(8)),
            ("Anchored", 8, 21, Some(4)),
            ("Literal", 12, 21, Some(8)),
        ],
    )
}

pub fn tag_nested() -> Sample {
    parsed(
        "service:\n  !!str name: api\n",
        &[
            ("Key", 0, 7, Some(4)),
            ("Literal", 0, 7, Some(0)),
            ("BlockMapping", 0, 26, Some(3)),
            ("Document", 0, 26, Some(5)),
            ("Pair", 0, 26, Some(2)),
            ("Stream", 0, 27, None),
            (":", 7, 8, Some(4)),
            ("BlockMapping", 8, 26, Some(4)),
            ("Tag", 11, 16, Some(10)),
            ("Key", 11, 21, Some(11)),
            ("Tagged", 11, 21, Some(9)),
            ("Pair", 11, 26, Some(7)),
            ("Literal", 17, 21, Some(10)),
            (":", 21, 22, Some(11)),
            ("Literal", 23, 26, Some(11)),
        ],
    )
}

pub fn eight() -> Sample {
    parsed(
        "a:\n  b:\n    c:\n      d:\n        e:\n          f:\n            g:\n              h: 1\n",
        &[
            ("Key", 0, 1, Some(4)),
            ("Literal", 0, 1, Some(0)),
            ("BlockMapping", 0, 81, Some(3)),
            ("Document", 0, 81, Some(5)),
            ("Pair", 0, 81, Some(2)),
            ("Stream", 0, 82, None),
            (":", 1, 2, Some(4)),
            ("BlockMapping", 2, 81, Some(4)),
            ("Key", 5, 6, Some(10)),
            ("Literal", 5, 6, Some(8)),
            ("Pair", 5, 81, Some(7)),
            (":", 6, 7, Some(10)),
            ("BlockMapping", 7, 81, Some(10)),
            ("Key", 12, 13, Some(15)),
            ("Literal", 12, 13, Some(13)),
            ("Pair", 12, 81, Some(12)),
            (":", 13, 14, Some(15)),
            ("BlockMapping", 14, 81, Some(15)),
            ("Key", 21, 22, Some(20)),
            ("Literal", 21, 22, Some(18)),
            ("Pair", 21, 81, Some(17)),
            (":", 22, 23, Some(20)),
            ("BlockMapping", 23, 81, Some(20)),
            ("Key", 32, 33, Some(25)),
            ("Literal", 32, 33, Some(23)),
            ("Pair", 32, 81, Some(22)),
            (":", 33, 34, Some(25)),
            ("BlockMapping", 34, 81, Some(25)),
            ("Key", 45, 46, Some(30)),
            ("Literal", 45, 46, Some(28)),
            ("Pair", 45, 81, Some(27)),
            (":", 46, 47, Some(30)),
            ("BlockMapping", 47, 81, Some(30)),
            ("Key", 60, 61, Some(35)),
            ("Literal", 60, 61, Some(33)),
            ("Pair", 60, 81, Some(32)),
            (":", 61, 62, Some(35)),
            ("BlockMapping", 62, 81, Some(35)),
            ("Key", 77, 78, Some(40)),
            ("Literal", 77, 78, Some(38)),
            ("Pair", 77, 81, Some(37)),
            (":", 78, 79, Some(40)),
            ("Literal", 80, 81, Some(40)),
        ],
    )
}

pub fn unfinished() -> Sample {
    parsed(
        "spring:\n  datasource:\n    url:\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 30, Some(3)),
            ("Document", 0, 30, Some(5)),
            ("Pair", 0, 30, Some(2)),
            ("Stream", 0, 31, None),
            (":", 6, 7, Some(4)),
            ("BlockMapping", 7, 30, Some(4)),
            ("Key", 10, 20, Some(10)),
            ("Literal", 10, 20, Some(8)),
            ("Pair", 10, 30, Some(7)),
            (":", 20, 21, Some(10)),
            ("BlockMapping", 21, 30, Some(10)),
            ("Key", 26, 29, Some(15)),
            ("Literal", 26, 29, Some(13)),
            ("Pair", 26, 30, Some(12)),
            (":", 29, 30, Some(15)),
        ],
    )
}

pub fn margin() -> Sample {
    parsed(
        "server:\nport: 1\n",
        &[
            ("Key", 0, 6, Some(2)),
            ("Literal", 0, 6, Some(0)),
            ("Pair", 0, 7, Some(3)),
            ("BlockMapping", 0, 15, Some(4)),
            ("Document", 0, 15, Some(5)),
            ("Stream", 0, 16, None),
            (":", 6, 7, Some(2)),
            ("Key", 8, 12, Some(9)),
            ("Literal", 8, 12, Some(7)),
            ("Pair", 8, 15, Some(3)),
            (":", 12, 13, Some(9)),
            ("Literal", 14, 15, Some(9)),
        ],
    )
}

pub fn flow_quote() -> Sample {
    parsed(
        "{ \"multi\n  line\": 1 }\n",
        &[
            ("{", 0, 1, Some(2)),
            ("Document", 0, 21, Some(3)),
            ("FlowMapping", 0, 21, Some(1)),
            ("Stream", 0, 22, None),
            ("Key", 2, 16, Some(6)),
            ("QuotedLiteral", 2, 16, Some(4)),
            ("Pair", 2, 19, Some(2)),
            (":", 16, 17, Some(6)),
            ("Literal", 18, 19, Some(6)),
            ("}", 20, 21, Some(2)),
        ],
    )
}

pub fn block_quote() -> Sample {
    parsed(
        "server:\n  \"multi\n   line\": 1\n",
        &[
            ("Key", 0, 6, Some(2)),
            ("Literal", 0, 6, Some(0)),
            ("Pair", 0, 25, Some(3)),
            ("BlockMapping", 0, 28, Some(4)),
            ("Document", 0, 28, Some(5)),
            ("Stream", 0, 29, None),
            (":", 6, 7, Some(2)),
            ("QuotedLiteral", 10, 25, Some(2)),
            ("⚠", 25, 25, Some(3)),
            (":", 25, 26, Some(10)),
            ("Pair", 25, 28, Some(3)),
            ("Literal", 27, 28, Some(10)),
        ],
    )
}

pub fn unclosed_only() -> Sample {
    parsed(
        "\"server\nport: 1\n",
        &[
            ("Document", 0, 16, Some(2)),
            ("QuotedLiteral", 0, 16, Some(0)),
            ("Stream", 0, 16, None),
        ],
    )
}

pub fn unclosed_after() -> Sample {
    parsed(
        "\"server\": localhost\n\"port\nname: x\n",
        &[
            ("Key", 0, 8, Some(2)),
            ("QuotedLiteral", 0, 8, Some(0)),
            ("Pair", 0, 19, Some(3)),
            ("BlockMapping", 0, 34, Some(4)),
            ("Document", 0, 34, Some(5)),
            ("Stream", 0, 34, None),
            (":", 8, 9, Some(2)),
            ("Literal", 10, 19, Some(2)),
            ("⚠", 20, 20, Some(3)),
            ("Key", 20, 34, Some(10)),
            ("Pair", 20, 34, Some(3)),
            ("QuotedLiteral", 20, 34, Some(9)),
        ],
    )
}

pub fn error_flow() -> Sample {
    parsed(
        "server: [1, {port: 1}, 2\nname: ok\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 34, Some(3)),
            ("Document", 0, 34, Some(5)),
            ("Pair", 0, 34, Some(2)),
            ("Stream", 0, 34, None),
            (":", 6, 7, Some(4)),
            ("[", 8, 9, Some(8)),
            ("FlowSequence", 8, 34, Some(4)),
            ("Item", 9, 10, Some(8)),
            ("Literal", 9, 10, Some(9)),
            (",", 10, 11, Some(8)),
            ("{", 12, 13, Some(13)),
            ("FlowMapping", 12, 21, Some(14)),
            ("Item", 12, 21, Some(8)),
            ("Key", 13, 17, Some(17)),
            ("Literal", 13, 17, Some(15)),
            ("Pair", 13, 20, Some(13)),
            (":", 17, 18, Some(17)),
            ("Literal", 19, 20, Some(17)),
            ("}", 20, 21, Some(13)),
            (",", 21, 22, Some(8)),
            ("Key", 23, 29, Some(26)),
            ("Literal", 23, 29, Some(22)),
            ("FlowMapping", 23, 33, Some(25)),
            ("Item", 23, 33, Some(8)),
            ("Pair", 23, 33, Some(24)),
            (":", 29, 30, Some(26)),
            ("Literal", 31, 33, Some(26)),
            ("⚠", 34, 34, Some(8)),
        ],
    )
}

pub fn error_seq() -> Sample {
    parsed(
        "server: [1, 2\nport: 3\n",
        &[
            ("Key", 0, 6, Some(4)),
            ("Literal", 0, 6, Some(0)),
            ("BlockMapping", 0, 22, Some(3)),
            ("Document", 0, 22, Some(5)),
            ("Pair", 0, 22, Some(2)),
            ("Stream", 0, 22, None),
            (":", 6, 7, Some(4)),
            ("[", 8, 9, Some(8)),
            ("FlowSequence", 8, 22, Some(4)),
            ("Item", 9, 10, Some(8)),
            ("Literal", 9, 10, Some(9)),
            (",", 10, 11, Some(8)),
            ("Key", 12, 18, Some(16)),
            ("Literal", 12, 18, Some(12)),
            ("FlowMapping", 12, 21, Some(15)),
            ("Item", 12, 21, Some(8)),
            ("Pair", 12, 21, Some(14)),
            (":", 18, 19, Some(16)),
            ("Literal", 20, 21, Some(16)),
            ("⚠", 22, 22, Some(8)),
        ],
    )
}

pub fn emoji() -> Sample {
    parsed(
        "😀key: 1\n",
        &[
            ("Key", 0, 5, Some(4)),
            ("Literal", 0, 5, Some(0)),
            ("BlockMapping", 0, 8, Some(3)),
            ("Document", 0, 8, Some(5)),
            ("Pair", 0, 8, Some(2)),
            ("Stream", 0, 9, None),
            (":", 5, 6, Some(4)),
            ("Literal", 7, 8, Some(4)),
        ],
    )
}
