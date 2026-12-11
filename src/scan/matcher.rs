use crate::domain::{Item, Priority, Tag, TagSet};
use crate::error::{Error, Result};
use aho_corasick::AhoCorasick;
use memchr::{memchr, memchr_iter, memrchr};
use regex::bytes::{Regex, RegexBuilder};
use std::path::Path;

const BINARY_SNIFF_LEN: usize = 8192;

pub const DEFAULT_REGEX: &str =
    r#"(//|#|<!--|;|/\*|\*|--|%|"""|'''|REM\s|(?:^|\s)::)\s*($TAGS)(?:\(([^)]+)\))?:((?-u:.)*)"#;

#[derive(Debug, Clone, Copy)]
pub struct MatchOptions<'a> {
    pub ignore_case: bool,
    pub require_colon: bool,
    pub custom_pattern: Option<&'a str>,
}

impl Default for MatchOptions<'_> {
    fn default() -> Self {
        Self {
            ignore_case: false,
            require_colon: true,
            custom_pattern: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Matcher {
    pattern: Option<Regex>,
    prefilter: Option<AhoCorasick>,
    tags: TagSet,
}

impl Matcher {
    pub fn new(tags: &TagSet, options: MatchOptions) -> Result<Self> {
        if tags.is_empty() {
            return Ok(Self {
                pattern: None,
                prefilter: None,
                tags: tags.clone(),
            });
        }
        Ok(Self {
            pattern: Some(build_regex(tags, options)?),
            prefilter: Some(build_prefilter(tags, options)),
            tags: tags.clone(),
        })
    }

    pub fn parse_file(&self, path: &Path) -> std::io::Result<Vec<Item>> {
        let bytes = std::fs::read(path)?;
        if is_binary(&bytes) {
            return Ok(Vec::new());
        }
        Ok(self.parse_content(&bytes))
    }

    fn parse_content(&self, content: &[u8]) -> Vec<Item> {
        let Some(prefilter) = &self.prefilter else {
            return Vec::new();
        };
        let mut items = Vec::new();
        let mut line_number = 1;
        let mut counted_to = 0;
        let mut next_line_start = 0;
        for hit in prefilter.find_iter(content) {
            if hit.start() < next_line_start {
                continue;
            }
            let start = memrchr(b'\n', &content[..hit.start()]).map_or(0, |i| i + 1);
            let end =
                memchr(b'\n', &content[hit.start()..]).map_or(content.len(), |i| hit.start() + i);
            line_number += memchr_iter(b'\n', &content[counted_to..start]).count();
            counted_to = start;
            let line = &content[start..end];
            if let Some(item) =
                self.parse_line(line.strip_suffix(b"\r").unwrap_or(line), line_number)
            {
                items.push(item);
            }
            next_line_start = end + 1;
        }
        items
    }

    fn parse_line(&self, line: &[u8], line_number: usize) -> Option<Item> {
        let captures = self.pattern.as_ref()?.captures(line)?;
        let tag_match = captures.get(2)?;
        let matched = String::from_utf8_lossy(tag_match.as_bytes());
        let tag = self
            .tags
            .canonical(&matched)
            .cloned()
            .unwrap_or_else(|| Tag::new(matched));

        Some(Item {
            priority: Priority::from_tag(&tag),
            tag,
            message: captures
                .get(4)
                .map(|m| String::from_utf8_lossy(m.as_bytes()).trim().to_string())
                .unwrap_or_default(),
            line: line_number,
            column: tag_match.start() + 1,
            author: captures
                .get(3)
                .map(|m| String::from_utf8_lossy(m.as_bytes()).into_owned()),
            blame: None,
        })
    }
}

fn build_regex(tags: &TagSet, options: MatchOptions) -> Result<Regex> {
    let template = options.custom_pattern.unwrap_or(DEFAULT_REGEX);
    let template = if options.custom_pattern.is_none() && !options.require_colon {
        template.replace(":((?-u:.)*)", r"(?:\s*$|(?:(?::|\s+)((?-u:.)*)))")
    } else {
        template.to_string()
    };

    let alternation = tags
        .iter()
        .map(|tag| regex::escape(tag))
        .collect::<Vec<_>>()
        .join("|");

    RegexBuilder::new(&template.replace("$TAGS", &alternation))
        .case_insensitive(options.ignore_case)
        .multi_line(true)
        .build()
        .map_err(|source| Error::CustomRegex {
            regex: options.custom_pattern.unwrap_or(DEFAULT_REGEX).to_string(),
            source: Box::new(source),
        })
}

fn build_prefilter(tags: &TagSet, options: MatchOptions) -> AhoCorasick {
    AhoCorasick::builder()
        .ascii_case_insensitive(options.ignore_case)
        .build(tags.iter().map(|tag| tag.as_str()))
        .expect("tag literals always build an automaton")
}

fn is_binary(bytes: &[u8]) -> bool {
    memchr(0, &bytes[..bytes.len().min(BINARY_SNIFF_LEN)]).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tags() -> TagSet {
        TagSet::new(&["TODO", "FIXME", "BUG"])
    }

    fn custom_parser(tags: &TagSet, case_sensitive: bool) -> Matcher {
        Matcher::new(
            tags,
            MatchOptions {
                ignore_case: !case_sensitive,
                custom_pattern: Some(r"(^|\s)($TAGS)(?:\(([^)]+)\))?(?::(.*))?$"),
                ..MatchOptions::default()
            },
        )
        .unwrap()
    }

    #[test]
    fn new_uses_default_options() {
        let parser = Matcher::new(&tags(), MatchOptions::default()).unwrap();
        assert!(parser.pattern.is_some());
    }

    #[test]
    fn invalid_custom_pattern_is_an_error() {
        let result = Matcher::new(
            &tags(),
            MatchOptions {
                custom_pattern: Some("(($TAGS)"),
                ..MatchOptions::default()
            },
        );

        assert!(matches!(result, Err(Error::CustomRegex { .. })));
    }

    #[test]
    fn empty_tags_disable_parsing() {
        let parser = Matcher::new(&TagSet::default(), MatchOptions::default()).unwrap();

        assert!(parser.pattern.is_none());
        assert!(
            parser
                .parse_line("// TODO: message".as_bytes(), 1)
                .is_none()
        );
        assert!(
            parser
                .parse_content("// TODO: message".as_bytes())
                .is_empty()
        );
    }

    #[test]
    fn parse_line_with_custom_regex_extracts_basic_fields() {
        let parser = custom_parser(&tags(), true);
        let item = parser
            .parse_line(" TODO: write more tests".as_bytes(), 7)
            .expect("expected TODO item");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.message, "write more tests");
        assert_eq!(item.author, None);
        assert_eq!(item.line, 7);
        assert_eq!(item.column, 2);
        assert_eq!(item.priority, Priority::from_tag("TODO"));
    }

    #[test]
    fn parse_line_with_custom_regex_extracts_author() {
        let parser = custom_parser(&tags(), true);
        let item = parser
            .parse_line(" FIXME(alice): handle edge case".as_bytes(), 3)
            .expect("expected FIXME item");

        assert_eq!(item.tag, "FIXME");
        assert_eq!(item.author.as_deref(), Some("alice"));
        assert_eq!(item.message, "handle edge case");
        assert_eq!(item.line, 3);
        assert_eq!(item.column, 2);
        assert_eq!(item.priority, Priority::from_tag("FIXME"));
    }

    #[test]
    fn parse_line_trims_message() {
        let parser = custom_parser(&tags(), true);
        let item = parser
            .parse_line(" TODO:   message with spaces   ".as_bytes(), 1)
            .expect("expected TODO item");

        assert_eq!(item.message, "message with spaces");
    }

    #[test]
    fn case_sensitive_parser_rejects_wrong_case() {
        let parser = custom_parser(&tags(), true);

        assert!(
            parser
                .parse_line(" todo: lower-case tag".as_bytes(), 1)
                .is_none()
        );
        assert!(
            parser
                .parse_line(" TODO: upper-case tag".as_bytes(), 1)
                .is_some()
        );
    }

    #[test]
    fn case_insensitive_parser_accepts_and_normalizes_tag() {
        let parser = custom_parser(&tags(), false);
        let item = parser
            .parse_line(" todo: lower-case tag".as_bytes(), 1)
            .expect("expected TODO item");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.message, "lower-case tag");
        assert_eq!(item.priority, Priority::from_tag("TODO"));
    }

    #[test]
    fn case_insensitive_parser_reports_the_configured_tag_spelling() {
        let tags = TagSet::new(&["ToDo", "FixMe"]);
        let parser = custom_parser(&tags, false);

        let item = parser
            .parse_line(" todo: mixed case normalization".as_bytes(), 1)
            .expect("expected TODO item");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.priority, Priority::Medium);
    }

    #[test]
    fn parse_content_collects_multiple_items_with_correct_line_numbers() {
        let parser = custom_parser(&tags(), false);
        let content = "\
first line
 TODO: first task
nothing here
 fixme(bob): second task
 BUG: third task";

        let items = parser.parse_content(content.as_bytes());

        assert_eq!(items.len(), 3);

        assert_eq!(items[0].tag, "TODO");
        assert_eq!(items[0].message, "first task");
        assert_eq!(items[0].line, 2);

        assert_eq!(items[1].tag, "FIXME");
        assert_eq!(items[1].author.as_deref(), Some("bob"));
        assert_eq!(items[1].message, "second task");
        assert_eq!(items[1].line, 4);

        assert_eq!(items[2].tag, "BUG");
        assert_eq!(items[2].message, "third task");
        assert_eq!(items[2].line, 5);
    }

    #[test]
    fn parse_file_reads_and_parses_content() {
        let parser = custom_parser(&tags(), false);

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("todo_parser_test_{unique}.txt"));

        fs::write(
            &path,
            "\
ignore
 TODO: from file
 FIXME(jane): also from file",
        )
        .unwrap();

        let items = parser.parse_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(items.len(), 2);

        assert_eq!(items[0].tag, "TODO");
        assert_eq!(items[0].message, "from file");
        assert_eq!(items[0].line, 2);

        assert_eq!(items[1].tag, "FIXME");
        assert_eq!(items[1].author.as_deref(), Some("jane"));
        assert_eq!(items[1].message, "also from file");
        assert_eq!(items[1].line, 3);
    }

    fn temp_file_path(name: &str) -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("todo_parser_test_{name}_{unique}.bin"))
    }

    #[test]
    fn parse_file_fast_skip_avoids_utf8_error_when_no_tag_present() {
        let parser = Matcher::new(&tags(), MatchOptions::default()).unwrap();
        let path = temp_file_path("no_tag_invalid_utf8");

        fs::write(&path, [0xFF, 0xFE, 0xFD, b'x', b'y', b'z']).unwrap();

        let items = parser.parse_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert!(items.is_empty());
    }

    #[test]
    fn parse_file_reads_invalid_utf8_lossily() {
        let parser = Matcher::new(&tags(), MatchOptions::default()).unwrap();
        let path = temp_file_path("tag_present_invalid_utf8");

        let mut content = b"// TODO: caf".to_vec();
        content.extend_from_slice(&[0xE9, b'\n']);
        fs::write(&path, content).unwrap();

        let items = parser.parse_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(items[0].message, "caf\u{FFFD}");
    }

    #[test]
    fn parse_file_skips_binary_files() {
        let parser = Matcher::new(&tags(), MatchOptions::default()).unwrap();
        let path = temp_file_path("binary");

        fs::write(&path, b"\x00\x01// TODO: in binary\n").unwrap();

        let items = parser.parse_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert!(items.is_empty());
    }

    #[test]
    fn parse_content_handles_crlf_line_endings() {
        let parser = Matcher::new(&tags(), MatchOptions::default()).unwrap();

        let items = parser.parse_content(b"// TODO: first\r\n// FIXME: second\r\n");

        assert_eq!(items.len(), 2);
        assert_eq!(items[1].message, "second");
        assert_eq!(items[1].line, 2);
    }

    #[test]
    fn parse_file_fast_skip_finds_case_insensitive_mixed_case_tag() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                ..MatchOptions::default()
            },
        )
        .unwrap();
        let path = temp_file_path("mixed_case_tag");

        fs::write(&path, "// tOdO: mixed case still matches\n").unwrap();

        let items = parser.parse_file(&path).unwrap();
        let _ = fs::remove_file(&path);

        assert_eq!(items.len(), 1);
        assert_eq!(items[0].tag, "TODO");
    }

    #[test]
    fn require_colon_true_does_not_match_default_pattern_without_colon() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        assert!(
            parser
                .parse_line("// TODO missing colon".as_bytes(), 1)
                .is_none()
        );
        assert!(
            parser
                .parse_line("// TODO: has colon".as_bytes(), 1)
                .is_some()
        );
    }

    #[test]
    fn require_colon_false_matches_default_pattern_with_or_without_colon() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                require_colon: false,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        let with_colon = parser.parse_line("// TODO: with colon".as_bytes(), 1);
        let with_space = parser.parse_line("// TODO with space".as_bytes(), 2);
        let bare_tag = parser.parse_line("// TODO".as_bytes(), 3);

        assert!(with_colon.is_some(), "should match with colon");
        assert!(
            with_space.is_some(),
            "should match with space when colon is optional"
        );
        assert!(
            bare_tag.is_some(),
            "should match bare tag when colon is optional"
        );

        let with_space = with_space.unwrap();
        assert_eq!(with_space.tag, "TODO");
        assert_eq!(with_space.message, "with space");

        let bare_tag = bare_tag.unwrap();
        assert_eq!(bare_tag.tag, "TODO");
        assert_eq!(bare_tag.message, "");
    }

    #[test]
    fn require_colon_false_rejects_false_positives() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                require_colon: false,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        assert!(
            parser
                .parse_line("// TODO.complete()".as_bytes(), 4)
                .is_none(),
            "tag followed by '.' must not match"
        );
        assert!(
            parser.parse_line("// todoList".as_bytes(), 5).is_none(),
            "tag embedded in a word must not match"
        );
    }

    #[test]
    fn require_colon_false_documents_double_colon_behavior() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                require_colon: false,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        let item = parser
            .parse_line("* TODO::module::fn".as_bytes(), 6)
            .expect("double-colon form should match current default regex behavior");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.message, ":module::fn");
    }

    #[test]
    fn custom_regex_can_support_non_default_syntax() {
        let tags = TagSet::new(&["TODO", "FIXME"]);
        let parser = Matcher::new(
            &tags,
            MatchOptions {
                ignore_case: true,
                custom_pattern: Some(r"(^|\s)\[($TAGS)\](?:\{([^}]+)\})?:(.*)$"),
                ..MatchOptions::default()
            },
        )
        .unwrap();

        let item = parser
            .parse_line("[todo]{alice}: custom format works".as_bytes(), 10)
            .expect("expected custom format to match");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.author.as_deref(), Some("alice"));
        assert_eq!(item.message, "custom format works");
        assert_eq!(item.line, 10);
        assert_eq!(item.priority, Priority::from_tag("TODO"));
    }

    #[test]
    fn default_regex_smoke_test_common_comment_styles() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        let slash = parser.parse_line("// TODO: implement feature".as_bytes(), 1);
        let hash = parser.parse_line("# FIXME: fix the bug".as_bytes(), 2);

        assert!(slash.is_some(), "default regex should match // TODO: ...");
        assert!(hash.is_some(), "default regex should match # FIXME: ...");

        let slash = slash.unwrap();
        assert_eq!(slash.tag, "TODO");
        assert_eq!(slash.message, "implement feature");

        let hash = hash.unwrap();
        assert_eq!(hash.tag, "FIXME");
        assert_eq!(hash.message, "fix the bug");
    }

    #[test]
    fn default_regex_matches_double_colon_at_line_start() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        let item = parser
            .parse_line(":: TODO: refactor this".as_bytes(), 1)
            .expect("line-start :: should match");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.message, "refactor this");
    }

    #[test]
    fn default_regex_matches_double_colon_after_whitespace() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        let item = parser
            .parse_line("let x = 1; :: TODO: cleanup".as_bytes(), 1)
            .expect(":: preceded by whitespace should match");

        assert_eq!(item.tag, "TODO");
        assert_eq!(item.message, "cleanup");
    }

    #[test]
    fn default_regex_rejects_double_colon_scope_resolution() {
        let parser = Matcher::new(
            &tags(),
            MatchOptions {
                ignore_case: true,
                ..MatchOptions::default()
            },
        )
        .unwrap();

        assert!(
            parser
                .parse_line("use std::io::Error;".as_bytes(), 1)
                .is_none(),
            "scope resolution must not match"
        );
        assert!(
            parser
                .parse_line("let x: std::io::TODO::Error = y;".as_bytes(), 2)
                .is_none(),
            "tag directly touching a preceding :: (no space) must not match"
        );
        assert!(
            parser
                .parse_line("Foo::Bar::Baz::new()".as_bytes(), 3)
                .is_none(),
            "chained scope resolution with no tag must not match"
        );
    }
}
