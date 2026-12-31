//! Extract links and fragments from markdown documents
use std::{collections::HashSet, str::FromStr};

use log::warn;
use pulldown_cmark::{
    CodeBlockKind, CowStr, Event, LinkType, Options, Parser, Tag, TagEnd, TextMergeWithOffset,
};

use crate::{
    checker::wikilink::wikilink,
    extract::{
        fragments::GithubHeadingIdGenerator, html::html5gum::extract_html_with_span,
        plaintext::extract_raw_uri_from_plaintext,
    },
    types::uri::raw::{
        OffsetSpanProvider, RawUri, RawUriSpan, SourceSpanProvider, SpanProvider as _,
    },
};

use super::html::html5gum::extract_html_fragments;

/// Returns the default markdown extensions used by lychee.
/// Sadly, `|` is not const for `Options` so we can't use a const global.
fn md_extensions() -> Options {
    Options::ENABLE_HEADING_ATTRIBUTES
        | Options::ENABLE_MATH
        | Options::ENABLE_WIKILINKS
        | Options::ENABLE_FOOTNOTES
}

/// Extract unparsed URL strings from a Markdown string.
// TODO: Refactor the extractor to reduce the complexity and number of lines.
#[expect(clippy::too_many_lines)]
pub(crate) fn extract_markdown(
    input: &str,
    include_verbatim: bool,
    include_indented_code_blocks: bool,
    include_wikilinks: bool,
) -> Vec<RawUri> {
    let mut inside_code_block = false;
    let mut inside_indented_code_block = false;
    let mut inside_link_label = false; // encountering `X` in `[X]()`
    let mut inside_extracted_link = false; // prevent double extraction when encountering `Text(X)` in `<X>` or `[[X]]`

    // HTML blocks come in chunks from pulldown_cmark, so we need to accumulate them
    let mut inside_html_block = false;
    let mut html_block_buffer = String::new();
    let mut html_block_start_offset = 0;

    let span_provider = SourceSpanProvider::from_input(input);
    let parser =
        TextMergeWithOffset::new(Parser::new_ext(input, md_extensions()).into_offset_iter());
    parser
        .filter_map(|(event, span)| match event {
            // A link.
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                ..
            }) => {
                match link_type {
                    // Inline link like `[foo](bar)`
                    // This is the most common link type
                    LinkType::Inline => {
                        inside_link_label = true;
                        Some(raw_uri(&dest_url, span_provider.span(span.start)))
                    }
                    // Reference without destination in the document, but resolved by the `broken_link_callback`
                    LinkType::Reference |
                    // Collapsed link like `[foo][]`
                    LinkType::ReferenceUnknown |
                    // Collapsed link like `[foo][]`
                    LinkType::Collapsed|
                    // Collapsed link without destination in the document, but resolved by the `broken_link_callback`
                    LinkType::CollapsedUnknown |
                    // Shortcut link like `[foo]`
                    LinkType::Shortcut |
                    // Shortcut without destination in the document, but resolved by the `broken_link_callback`
                    LinkType::ShortcutUnknown => {
                        inside_link_label = true;
                        // For reference links, create RawUri directly to handle relative file paths
                        // that linkify doesn't recognize as URLs
                        Some(raw_uri(&dest_url, span_provider.span(span.start)))
                    },
                    // Autolink like `<http://foo.bar/baz>`
                    LinkType::Autolink |
                    // Email address in autolink like `<john@example.org>`
                    LinkType::Email => {
                        inside_extracted_link  = true;
                        let span_provider = get_email_span_provider(&span_provider, &span, link_type);
                        Some(extract_raw_uri_from_plaintext(&dest_url, &span_provider))
                    }
                    // Wiki URL (`[[http://example.com]]`)
                    LinkType::WikiLink { has_pothole } => {
                        // Exclude WikiLinks if not explicitly enabled
                        if !include_wikilinks {
                            return None;
                        }
                        inside_extracted_link = true;
                        // Ignore gitlab toc notation: https://docs.gitlab.com/user/markdown/#table-of-contents
                        if ["_TOC_".to_string(), "TOC".to_string()].contains(&dest_url.to_string()) {
                            return None;
                        }

                        if let Ok(wikilink) = wikilink(&dest_url, has_pothole) {
                            Some(vec![RawUri {
                                text: wikilink.to_string(),
                                element: Some("a".to_string()),
                                attribute: Some("wikilink".to_string()),
                                // wiki links start with `[[`, so offset the span by `2`
                                span: span_provider.span(span.start + 2)
                            }])
                        } else {
                            warn!("The wikilink destination url {dest_url} could not be cleaned by removing potholes and fragments");
                            None
                        }
                    }
                }
            }

            Event::Start(Tag::Image { dest_url, .. }) => Some(extract_image(&dest_url, span_provider.span(span.start))),

            // A code block (inline or fenced).
            Event::Start(Tag::CodeBlock(kind)) => {
                inside_code_block = true;
                inside_indented_code_block = matches!(kind, CodeBlockKind::Indented);
                None
            }
            Event::End(TagEnd::CodeBlock) => {
                inside_code_block = false;
                inside_indented_code_block = false;
                None
            }

            // A text node.
            Event::Text(txt) => {
                if inside_extracted_link
                    || (inside_link_label && !include_verbatim)
                    || (inside_code_block
                        && !include_verbatim
                        && !(inside_indented_code_block && include_indented_code_blocks)) {
                    None
                } else {
                    Some(extract_raw_uri_from_plaintext(
                        &txt,
                        &OffsetSpanProvider { offset: span.start, inner: &span_provider }
                    ))
                }
            }

            // Start of an HTML block
            Event::Start(Tag::HtmlBlock) => {
                inside_html_block = true;
                html_block_buffer.clear();
                html_block_start_offset = span.start;
                None
            }

            // End of an HTML block - process accumulated HTML
            Event::End(TagEnd::HtmlBlock) => {
                inside_html_block = false;
                if html_block_buffer.is_empty() {
                    None
                } else {
                    Some(extract_html_with_span(
                        &html_block_buffer,
                        include_verbatim,
                        OffsetSpanProvider {
                            offset: html_block_start_offset,
                            inner: &span_provider
                        }
                    ))
                }
            }

            // An HTML node
            Event::Html(html) => {
                if inside_html_block {
                    // Accumulate HTML chunks within a block
                    html_block_buffer.push_str(&html);
                    None
                } else {
                    // Standalone HTML (not part of a block) - process immediately
                    Some(extract_html_with_span(
                        &html,
                        include_verbatim,
                        OffsetSpanProvider { offset: span.start, inner: &span_provider }
                    ))
                }
            }

            // Inline HTML (not part of a block)
            Event::InlineHtml(html) => {
                Some(extract_html_with_span(
                    &html,
                    include_verbatim,
                    OffsetSpanProvider { offset: span.start, inner: &span_provider }
                ))
            }

            // An inline code node.
            Event::Code(code) => {
                if include_verbatim {
                    // inline code starts with '`', so offset the span by `1`.
                    Some(extract_raw_uri_from_plaintext(
                        &code,
                        &OffsetSpanProvider { offset: span.start + 1, inner: &span_provider }
                    ))
                } else {
                    None
                }
            }

            Event::End(TagEnd::Link) => {
                inside_link_label = false;
                inside_extracted_link = false;
                None
            }

            #[expect(clippy::match_same_arms, reason = "Skip footnote references and definitions explicitly - they're not links to check")]
            Event::FootnoteReference(_) | Event::Start(Tag::FootnoteDefinition(_)) | Event::End(TagEnd::FootnoteDefinition) => None,

            // Silently skip over other events
            _ => None,
        })
        .flatten()
        .collect()
}

fn get_email_span_provider<'a>(
    span_provider: &'a SourceSpanProvider<'_>,
    span: &std::ops::Range<usize>,
    link_type: LinkType,
) -> OffsetSpanProvider<'a> {
    let offset = match link_type {
        // We don't know how the link starts, so don't offset the span.
        LinkType::Reference | LinkType::CollapsedUnknown | LinkType::ShortcutUnknown => 0,
        // These start all with `[` or `<`, so offset the span by `1`.
        LinkType::ReferenceUnknown
        | LinkType::Collapsed
        | LinkType::Shortcut
        | LinkType::Autolink
        | LinkType::Email => 1,
        _ => {
            debug_assert!(false, "Unexpected email link type: {link_type:?}");
            0
        }
    };

    OffsetSpanProvider {
        offset: span.start + offset,
        inner: span_provider,
    }
}

/// Emulate `<img src="...">` tag to be compatible with HTML links.
/// We might consider using the actual Markdown `LinkType` for better granularity in the future.
fn extract_image(dest_url: &CowStr<'_>, span: RawUriSpan) -> Vec<RawUri> {
    vec![RawUri {
        text: dest_url.to_string(),
        element: Some("img".to_string()),
        attribute: Some("src".to_string()),
        span,
    }]
}

/// Emulate `<a href="...">` tag to be compatible with HTML links.
/// We might consider using the actual Markdown `LinkType` for better granularity in the future.
fn raw_uri(dest_url: &CowStr<'_>, span: RawUriSpan) -> Vec<RawUri> {
    vec![RawUri {
        text: dest_url.to_string(),
        element: Some("a".to_string()),
        attribute: Some("href".to_string()),
        // Sadly, we don't know how long the `foo` part in `[foo](bar)` is,
        // so the span points to the `[` and not to the `b`.
        span,
    }]
}

/// Extract fragments/anchors from a Markdown string.
///
/// Fragments are generated from headings using the same unique kebab case method as GitHub.
/// If a [heading attribute][] is present, this will be added to the fragment set
/// **alongside** the other generated fragment. It means a single heading such as
/// `## Frag 1 {#frag-2}` would generate two fragments.
///
/// Preceding `#id` attributes follow a subset of `MyST`'s [block attributes]: a
/// single-line attribute block before an ATX or Setext heading, optionally
/// separated by blank lines. Literal code and escaped braces do not declare IDs.
/// Headings inside blockquotes are supported too.
///
/// Like mdit-py-plugins 0.6.1, we require the line to start and end with braces,
/// but only interpret the first group; trailing groups or text are ignored.
/// Within that group, the last `#id` wins and quoted values are skipped.
/// This is not a full `MyST` attribute parser: groups stacked on separate lines,
/// `id=value`, comments, and attributes on non-heading blocks are not supported.
///
/// [heading attribute]: https://github.com/pulldown-cmark/pulldown-cmark/blob/94e7011a22a235e3abc5c5d6f3615192a6b1e42b/pulldown-cmark/specs/heading_attrs.txt
/// [block attributes]: https://mdit-py-plugins.readthedocs.io/en/latest/#mdit_py_plugins.attrs.attrs_block_plugin
pub(crate) fn extract_markdown_fragments(input: &str) -> HashSet<String> {
    let mut in_heading = false;
    let mut in_paragraph = false;
    let mut heading_text = String::new();
    // Explicit ID parsed from pulldown-cmark's inline heading attribute support,
    // e.g. `## Heading {#custom-id}`.
    let mut heading_id: Option<CowStr<'_>> = None;
    // Explicit ID parsed from a standalone attribute paragraph immediately
    // before a heading, e.g. `{#custom-id}\n## Heading`.
    let mut heading_block_id: Option<HeadingId> = None;
    let mut paragraph_id: Option<HeadingId> = None;
    let mut heading_text_start = 0;
    // Block attributes are emitted as the paragraph before the heading they
    // belong to, so keep one pending ID until the next block starts.
    let mut pending_heading_block_id: Option<HeadingId> = None;
    let mut id_generator = GithubHeadingIdGenerator::new();

    let mut out = HashSet::new();

    for (event, range) in Parser::new_ext(input, md_extensions()).into_offset_iter() {
        match event {
            Event::Start(Tag::Heading { id, .. }) => {
                heading_block_id = pending_heading_block_id.take();
                heading_text_start = range.start;
                // CommonMark includes a preceding attribute line in a Setext
                // heading. Keep it out of the generated heading text.
                if let Some((first_line, rest)) = input[range.clone()].split_once('\n')
                    && rest.lines().nth(1).is_some()
                    && let Some(block_id) = extract_block_heading_id(first_line)
                {
                    heading_block_id = Some(block_id);
                    heading_text_start += first_line.len() + 1;
                }
                heading_id = id;
                in_heading = true;
            }
            Event::Start(Tag::Paragraph) => {
                pending_heading_block_id = None;
                // Inspect source, not decoded inline events: code spans and
                // escaped braces must remain literal text.
                paragraph_id = extract_block_heading_id(&input[range]);
                in_paragraph = true;
            }
            Event::Start(_) if !in_heading && !in_paragraph => {
                pending_heading_block_id = None;
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some(frag) = heading_id.take() {
                    out.insert(frag.to_string());
                }

                if let Some(frag) = heading_block_id.take() {
                    out.insert(frag.into_string());
                }

                if !heading_text.is_empty() {
                    let id = id_generator.generate(&heading_text);
                    out.insert(id);
                    heading_text.clear();
                }

                in_heading = false;
            }
            Event::End(TagEnd::Paragraph) => {
                pending_heading_block_id = paragraph_id.take();
                in_paragraph = false;
            }
            Event::Text(text) | Event::Code(text)
                if in_heading && range.start >= heading_text_start =>
            {
                heading_text.push_str(&text);
            }

            // An HTML node
            Event::Html(html) | Event::InlineHtml(html) => {
                pending_heading_block_id = None;
                out.extend(extract_html_fragments(&html));
            }

            // Silently skip over other events
            _ => (),
        }
    }
    out
}

fn extract_block_heading_id(text: &str) -> Option<HeadingId> {
    let text = text.trim();
    if text.lines().count() != 1 {
        return None;
    }
    let inner = strip_braces(text)?;
    let attribute = find_heading_id_attribute(inner)?;
    HeadingId::from_str(attribute).ok()
}

/// Find the last `#id` in the first group after removing the outer braces.
fn find_heading_id_attribute(inner: &str) -> Option<&str> {
    // Keep quoted attribute values together so e.g. title="a #not-an-id"
    // cannot introduce an ID. MyST uses the last ID in an attribute group:
    // its parser processes tokens in order, overwriting attributes["id"].
    // https://github.com/executablebooks/mdit-py-plugins/blob/da70e05b7630c38047d1921ef21d1aadc34c1ea9/mdit_py_plugins/attrs/parse.py#L60-L81
    let mut quoted = false;
    let mut escaped = false;
    let mut attribute_start = 0;
    let mut id = None;

    // Restore the stripped closing delimiter so the last token is handled too.
    for (index, character) in inner
        .char_indices()
        .chain(std::iter::once((inner.len(), '}')))
    {
        if escaped {
            escaped = false;
        } else if quoted && character == '\\' {
            escaped = true;
        } else if character == '"' {
            quoted = !quoted;
        } else if !quoted {
            match character {
                '{' | '%' => return None,
                c if c.is_whitespace() || c == '}' => {
                    let attribute = &inner[attribute_start..index];
                    if attribute.starts_with('#') && attribute.len() > 1 {
                        id = Some(attribute);
                    }
                    if c == '}' {
                        // MyST stops at the first group, ignoring trailing input.
                        // https://github.com/executablebooks/mdit-py-plugins/blob/da70e05b7630c38047d1921ef21d1aadc34c1ea9/mdit_py_plugins/attrs/index.py#L212-L219
                        return id;
                    }
                    attribute_start = index + c.len_utf8();
                }
                _ => {}
            }
        }
    }
    None
}

/// Remove exactly one outer pair of braces, leaving the contents unchanged.
fn strip_braces(text: &str) -> Option<&str> {
    text.strip_prefix('{')?.strip_suffix('}')
}

struct HeadingId(String);

impl HeadingId {
    fn into_string(self) -> String {
        self.0
    }
}

impl FromStr for HeadingId {
    type Err = ();

    fn from_str(attribute: &str) -> Result<Self, Self::Err> {
        let id = attribute.strip_prefix('#').ok_or(())?;

        if id.is_empty() {
            return Err(());
        }

        Ok(Self(id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use rstest::rstest;
    use test_utils::load_fixture;

    use crate::types::uri::raw::span;

    use super::*;

    #[rstest]
    #[case::last_id("#first #second", Some("#second"))]
    #[case::first_group("#first} {#second", Some("#first"))]
    #[case::quoted_id(r#"title="a #fake" #real"#, Some("#real"))]
    #[case::quoted_brace(r#"#real title="}""#, Some("#real"))]
    #[case::escaped_quote(r#"#real title="a \" }""#, Some("#real"))]
    #[case::unclosed_quote(r#"#real title="unclosed"#, None)]
    #[case::nested_group("{ #nested }", None)]
    #[case::empty("", None)]
    fn test_find_heading_id_attribute(#[case] inner: &str, #[case] expected: Option<&str>) {
        assert_eq!(find_heading_id_attribute(inner), expected);
    }

    #[rstest]
    #[case::wrapped("{foo}", Some("foo"))]
    #[case::missing_closing("{foo", None)]
    #[case::missing_opening("foo}}", None)]
    #[case::unwrapped("foo", None)]
    #[case::empty_input("", None)]
    #[case::empty_contents("{}", Some(""))]
    #[case::opening_only("{", None)]
    #[case::closing_only("}", None)]
    #[case::reversed("}{", None)]
    #[case::nested("{{foo}}", Some("{foo}"))]
    #[case::extra_closing("{foo}}", Some("foo}"))]
    #[case::whitespace_preserved("{ foo }", Some(" foo "))]
    #[case::outer_whitespace(" {foo} ", None)]
    #[case::unicode("{日本語}", Some("日本語"))]
    fn test_strip_braces(#[case] input: &str, #[case] expected: Option<&str>) {
        assert_eq!(strip_braces(input), expected);
    }

    #[rstest]
    #[case::id("{#heading-id}", Some("heading-id"))]
    #[case::other_attributes("{.class #heading-id key=value}", Some("heading-id"))]
    #[case::whitespace(" \t{  #heading-id\t }\r\n", Some("heading-id"))]
    #[case::unicode("{#日本語}", Some("日本語"))]
    #[case::last_id("{#first #second}", Some("second"))]
    #[case::skip_empty_id("{# #valid}", Some("valid"))]
    #[case::empty_input("", None)]
    #[case::empty_attributes("{}", None)]
    #[case::empty_id("{#}", None)]
    #[case::no_id("{.class key=value}", None)]
    #[case::plain_text("{foo}", None)]
    #[case::missing_closing("{#foo", None)]
    #[case::missing_opening("#foo}}", None)]
    #[case::unwrapped("#foo", None)]
    #[case::code_span("`{#foo}`", None)]
    #[case::escaped_brace(r"\{#foo}", None)]
    #[case::multiline_lf("{.class\n#foo}", None)]
    #[case::multiline_crlf("{.class\r\n#foo}", None)]
    #[case::multiple_blocks("{#first}\n{#second}", None)]
    #[case::multiple_groups("{ #first } { #second }", Some("first"))]
    #[case::adjacent_groups("{#first}{#second}", Some("first"))]
    #[case::last_id_in_first_group("{#first #second} {#third}", Some("second"))]
    #[case::trailing_text_before_final_brace("{#first} ignored}", Some("first"))]
    #[case::trailing_text_without_final_brace("{#first} ignored", None)]
    #[case::ignored_malformed_group(r#"{#first} {title="unclosed}"#, Some("first"))]
    #[case::quoted_brace_before_group(r#"{#first title="}"} {#second}"#, Some("first"))]
    #[case::escaped_quote_before_group(r#"{#first title="a \" }"} {#second}"#, Some("first"))]
    #[case::empty_first_group("{} {#second}", None)]
    #[case::between_empty_groups("{} #between-empty-sets {}", None)]
    #[case::nested_spaced("{{ #double-braced }}", None)]
    #[case::nested_tight("{{#double-braced-no-space}}", None)]
    #[case::quoted_value(r#"{#real title="a #not-an-id"}"#, Some("real"))]
    #[case::quoted_value_before_id(r#"{title="a #not-an-id" #real}"#, Some("real"))]
    #[case::quoted_value_without_id(r#"{title="a #not-an-id"}"#, None)]
    #[case::escaped_quote(r#"{#real title="a \" #not-an-id"}"#, Some("real"))]
    #[case::unclosed_quote(r#"{#real title="unclosed}"#, None)]
    #[case::unsupported_comment("{#real % #not-an-id %}", None)]
    #[case::quoted_percent(r#"{#real title="100%"}"#, Some("real"))]
    #[case::quoted_opening_brace(r#"{#real title="{"}"#, Some("real"))]
    #[case::quoted_closing_brace(r#"{#real title="}"}"#, Some("real"))]
    #[case::quoted_syntax_before_id(r#"{title="{#fake} 100%" #real}"#, Some("real"))]
    #[case::quoted_syntax_after_escaped_quote(r#"{#real title="a \" {%}"}"#, Some("real"))]
    #[case::unquoted_percent_after_value(r#"{#real title="ok" % comment %}"#, None)]
    #[case::unquoted_opening_brace_after_value(r#"{#real title="ok" {}"#, None)]
    #[case::extra_closing_brace_after_value(r#"{#real title="ok" }}"#, Some("real"))]
    fn test_extract_block_heading_id(#[case] input: &str, #[case] expected: Option<&str>) {
        let actual = extract_block_heading_id(input).map(HeadingId::into_string);
        assert_eq!(actual.as_deref(), expected);
    }

    const MD_INPUT: &str = r#"
# A Test

Some link in text [here](https://foo.com)

## A test {#well-still-the-same-test}

Code:

```bash
https://bar.com/123
```

or inline like `https://bar.org` for instance.

### Some `code` in a heading.

[example](http://example.com)

<span id="the-end">The End</span>
        "#;

    #[test]
    fn test_extract_fragments() {
        let expected = [
            "a-test",
            "a-test-1",
            "well-still-the-same-test",
            "some-code-in-a-heading",
            "the-end",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();

        let actual = extract_markdown_fragments(MD_INPUT);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_extract_fragments_unicode() {
        let md = load_fixture!("fragments/heading-ids.md");

        let expected = [
            "\u{fe0f}-c",
            "\u{fe0f}-mit-许可证",
            "\u{fe0f}\u{20e3}-b",
            "a--c",
            "a-b-c",
            "a-b-c-1",
            "an--emdash",
            "foo",
            "foo-1",
            "foo-1-1",
            "foo-2",
            "foo-3",
            "à-á-â-ã-ä-å-or-à-á-â-ã-ä-å",
            "νατου-γιαννησ-sigma-final-position",
            "σκοπός-κάθε-sigma-initial-position",
            "🅰\u{fe0f}-d",
        ]
        .into_iter()
        .map(str::to_string)
        .collect();

        let actual = extract_markdown_fragments(&md);
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_extract_fragments_from_preceding_heading_attributes() {
        let markdown = r"
# Attribute-list anchor test

{#block-id}
### Heading two
";

        let actual = extract_markdown_fragments(markdown);

        assert!(actual.contains("block-id"));
        assert!(actual.contains("heading-two"));
    }

    // Cases from https://github.com/lycheeverse/lychee/pull/2250#pullrequestreview-4606456065.
    // Expectations follow mdit-py-plugins 0.6.1, including ignored trailing groups.
    #[rstest]
    #[case::spaces("{ #spaces-around }\n# a", &["a", "spaces-around"])]
    #[case::text_before("a {#text-before}\n# a", &["a"])]
    #[case::text_after("{#text-after} a\n# a", &["a"])]
    #[case::line_before("a\n{#line-before}\n# a", &["a"])]
    #[case::blank_line("{#line-between}\n\n# a", &["a", "line-between"])]
    #[case::fenced_code("```\n{#inside-code-block}\n```\n# a", &["a"])]
    #[case::inline_code("`{#inside-code-inline}`\n# a", &["a"])]
    #[case::emphasis("*{#inside-bold}*\n# a", &["a"])]
    #[case::blockquote("> {#inside-quote}\n> # a", &["a", "inside-quote"])]
    #[case::multiple_groups("{ #multiple-attributes } { #multiple-attributes2 }\n# a", &["a", "multiple-attributes"])]
    #[case::multiple_groups_setext("{#first} {#second}\nHeading\n=======", &["heading", "first"])]
    #[case::between_empty_groups("{} #between-empty-sets {}\n# a", &["a"])]
    #[case::nested_spaced("{{ #double-braced }}\n# a", &["a"])]
    #[case::nested_tight("{{#double-braced-no-space}}\n# a", &["a"])]
    #[case::multiline("{\n#across-lines\n}\n# a", &["a"])]
    fn test_block_heading_attribute_review_cases(
        #[case] markdown: &str,
        #[case] expected: &[&str],
    ) {
        let expected = expected.iter().map(|id| (*id).to_string()).collect();
        assert_eq!(extract_markdown_fragments(markdown), expected);
    }

    #[rstest]
    #[case::code_span("`{#ghost}`")]
    #[case::escaped_brace(r"\{#ghost}")]
    #[case::emphasis("**{#ghost}**")]
    #[case::link_label("[{#ghost}](target)")]
    fn test_extract_fragments_from_preceding_heading_attributes_ignores_literals(
        #[case] attribute: &str,
    ) {
        let markdown = format!("{attribute}\n## Heading\n");
        let actual = extract_markdown_fragments(&markdown);
        let expected = HashSet::from(["heading".to_string()]);

        assert_eq!(actual, expected);
    }

    #[rstest]
    fn test_extract_fragments_from_preceding_setext_heading_attributes(
        #[values("=======", "-------")] underline: &str,
        #[values("\n", "\r\n")] newline: &str,
    ) {
        let markdown = [
            "{#block-id}",
            "Heading *with* `code`",
            underline,
            "",
            "## Heading with code",
        ]
        .join(newline);
        let actual = extract_markdown_fragments(&markdown);
        let expected = HashSet::from([
            "block-id".to_string(),
            "heading-with-code".to_string(),
            "heading-with-code-1".to_string(),
        ]);

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_extract_fragments_from_preceding_heading_attributes_ignores_non_heading_blocks() {
        let markdown = r"
{#not-a-heading-id}

This paragraph consumes the pending block attribute.

### Heading two
";

        let actual = extract_markdown_fragments(markdown);

        assert!(!actual.contains("not-a-heading-id"));
        assert!(actual.contains("heading-two"));
    }

    #[test]
    fn test_extract_fragments_from_preceding_heading_attributes_ignores_missing_id() {
        let markdown = r"
{.class key=value #}
### Heading two
";

        let actual = extract_markdown_fragments(markdown);

        assert!(!actual.contains(""));
        assert!(actual.contains("heading-two"));
    }

    #[test]
    fn test_skip_verbatim() {
        let expected = vec![
            RawUri {
                text: "https://foo.com".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(4, 19),
            },
            RawUri {
                text: "http://example.com".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(18, 1),
            },
        ];

        let uris = extract_markdown(MD_INPUT, false, false, false);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_include_indented_code_blocks() {
        let input = r#"# Example

!!! info "What are panes?"

    Check out the [documentation page on panes](https://learn.microsoft.com/en-us/windows/terminal/panes) to learn more.

=== "Tab"

    The glossary is [appended](https://facelessuser.github.io/pymdown-extensions/extensions/snippets/#auto-append-snippets).

```sh
curl -fsSL https://get.chezmoi.io | sh
```
"#;
        let expected = vec![
            "https://learn.microsoft.com/en-us/windows/terminal/panes",
            "https://facelessuser.github.io/pymdown-extensions/extensions/snippets/#auto-append-snippets",
        ];
        let texts = |include_verbatim, include_indented| -> Vec<String> {
            extract_markdown(input, include_verbatim, include_indented, false)
                .into_iter()
                .map(|uri| uri.text)
                .collect()
        };

        assert!(texts(false, false).is_empty());
        assert_eq!(texts(false, true), expected);
        let all = texts(true, false);
        assert_eq!(all.len(), 3);
        assert!(all.contains(&"https://get.chezmoi.io".to_string()));

        // Inline code stays skipped unless `include_verbatim` is set.
        let inline = "`https://inline.example.com`\n";
        assert!(extract_markdown(inline, false, true, false).is_empty());
        assert_eq!(extract_markdown(inline, true, false, false).len(), 1);
    }

    #[test]
    fn test_include_verbatim() {
        let expected = vec![
            RawUri {
                text: "https://foo.com".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(4, 19),
            },
            RawUri {
                text: "https://bar.com/123".to_string(),
                element: None,
                attribute: None,
                span: span(11, 1),
            },
            RawUri {
                text: "https://bar.org".to_string(),
                element: None,
                attribute: None,
                span: span(14, 17),
            },
            RawUri {
                text: "http://example.com".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(18, 1),
            },
        ];

        let uris = extract_markdown(MD_INPUT, true, false, false);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_skip_verbatim_html() {
        let input = "
<code>
http://link.com
</code>
<pre>
Some pre-formatted http://pre.com
</pre>";

        let expected = vec![];

        let uris = extract_markdown(input, false, false, false);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_markdown_math() {
        let input = r"
$$
[\psi](\mathbf{L})
$$
";
        let uris = extract_markdown(input, true, false, false);
        assert_eq!(uris, []);
    }

    #[test]
    fn test_single_word_footnote_is_not_detected_as_link() {
        let markdown = "This footnote is[^actually] a link.\n\n[^actually]: not";
        let expected = vec![];
        let uris = extract_markdown(markdown, true, false, false);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_underscore_in_urls_middle() {
        let markdown = r"https://example.com/_/foo";
        let expected = vec![RawUri {
            text: "https://example.com/_/foo".to_string(),
            element: None,
            attribute: None,
            span: span(1, 1),
        }];
        let uris = extract_markdown(markdown, true, false, false);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_underscore_in_urls_end() {
        let markdown = r"https://example.com/_";
        let expected = vec![RawUri {
            text: "https://example.com/_".to_string(),
            element: None,
            attribute: None,
            span: span(1, 1),
        }];
        let uris = extract_markdown(markdown, true, false, false);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_wiki_link() {
        let markdown = r"[[https://example.com/destination]]";
        let expected = vec![RawUri {
            text: "https://example.com/destination".to_string(),
            element: Some("a".to_string()),
            attribute: Some("wikilink".to_string()),
            span: span(1, 3),
        }];
        let uris = extract_markdown(markdown, true, false, true);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_multiple_wiki_links() {
        let markdown = r"[[https://example.com/destination]][[https://example.com/source]]";
        let expected = vec![
            RawUri {
                text: "https://example.com/destination".to_string(),
                element: Some("a".to_string()),
                attribute: Some("wikilink".to_string()),
                span: span(1, 3),
            },
            RawUri {
                text: "https://example.com/source".to_string(),
                element: Some("a".to_string()),
                attribute: Some("wikilink".to_string()),
                span: span(1, 38),
            },
        ];
        let uris = extract_markdown(markdown, true, false, true);
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_ignore_gitlab_toc() {
        let markdown = r"[[_TOC_]][TOC]";
        let uris = extract_markdown(markdown, true, false, true);
        assert_eq!(uris, []);
    }

    /// Don't extract the text of autolinks, as this is the link itself already.
    /// Prevents a regression of <https://github.com/lycheeverse/lychee/issues/2150>
    #[test]
    fn test_autolink() {
        let markdown = "<http://example>";
        assert_eq!(extract_markdown(markdown, false, false, false).len(), 1);
        assert_eq!(extract_markdown(markdown, true, false, false).len(), 1);
    }

    #[test]
    fn test_link_text_not_checked() {
        // Test that link text is not extracted as a separate link by default
        let markdown =
            r"[https://lycheerepublic.gov/notexist (archive.org link)](https://example.com)";
        let uris = extract_markdown(markdown, false, false, false);

        // Should only extract the destination URL, not the link text
        let expected = vec![RawUri {
            text: "https://example.com".to_string(),
            element: Some("a".to_string()),
            attribute: Some("href".to_string()),
            span: span(1, 1),
        }];

        assert_eq!(uris, expected);
        assert_eq!(
            uris.len(),
            1,
            "Should only find destination URL, not link text"
        );
    }

    #[test]
    fn test_link_text_checked_with_include_verbatim() {
        // Test that link text IS extracted when include_verbatim is true
        let markdown =
            r"[https://lycheerepublic.gov/notexist (archive.org link)](https://example.com)";
        let uris = extract_markdown(markdown, true, false, false);

        // Should extract both the link text AND the destination URL
        let expected = vec![
            RawUri {
                text: "https://example.com".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(1, 1),
            },
            RawUri {
                text: "https://lycheerepublic.gov/notexist".to_string(),
                element: None,
                attribute: None,
                span: span(1, 2),
            },
        ];

        assert_eq!(
            uris.len(),
            2,
            "Should find both destination URL and link text"
        );
        // Check that both expected URLs are present (order might vary)
        for expected_uri in expected {
            assert!(
                uris.contains(&expected_uri),
                "Missing expected URI: {expected_uri:?}"
            );
        }
    }

    #[test]
    fn test_reference_links_extraction() {
        // Test that all types of reference links are extracted correctly
        let markdown = r"
Inline link: [link1](target1.md)

Reference link: [link2][ref2]
Collapsed link: [link3][]
Shortcut link: [link4]

[ref2]: target2.md
[link3]: target3.md
[link4]: target4.md
";
        let uris = extract_markdown(markdown, false, false, false);

        let expected = vec![
            RawUri {
                text: "target1.md".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(2, 14),
            },
            RawUri {
                text: "target2.md".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(4, 17),
            },
            RawUri {
                text: "target3.md".to_string(),
                element: Some("a".to_string()),
                attribute: Some("href".to_string()),
                span: span(5, 17),
            },
            RawUri {
                text: "target4.md".to_string(),
                element: Some("a".to_string()),
                span: span(6, 16),
                attribute: Some("href".to_string()),
            },
        ];

        assert_eq!(uris.len(), 4, "Should extract all four link types");

        // Check that all expected URIs are present (order might vary)
        for expected_uri in expected {
            assert!(
                uris.contains(&expected_uri),
                "Missing expected URI: {expected_uri:?}. Found: {uris:?}"
            );
        }
    }

    #[test]
    fn test_clean_wikilink() {
        let markdown = r"
[[foo|bar]]
[[foo#bar]]
[[foo#bar|baz]]
";
        let uris = extract_markdown(markdown, true, false, true);
        let expected = vec![
            RawUri {
                text: "foo".to_string(),
                element: Some("a".to_string()),
                attribute: Some("wikilink".to_string()),
                span: span(2, 3),
            },
            RawUri {
                text: "foo".to_string(),
                element: Some("a".to_string()),
                attribute: Some("wikilink".to_string()),
                span: span(3, 3),
            },
            RawUri {
                text: "foo".to_string(),
                element: Some("a".to_string()),
                attribute: Some("wikilink".to_string()),
                span: span(4, 3),
            },
        ];
        assert_eq!(uris, expected);
    }

    #[test]
    fn test_nested_html() {
        let input = r#"<Foo>
          <Bar href="https://example.com" >
          Some text
          </Bar>
        </Foo>"#;

        let expected = vec![RawUri {
            text: "https://example.com".to_string(),
            element: Some("bar".to_string()),
            attribute: Some("href".to_string()),
            span: span(2, 22),
        }];

        let uris = extract_markdown(input, false, false, false);

        assert_eq!(uris, expected);
    }

    #[test]
    fn test_wikilink_extraction_returns_none_on_empty_links() {
        let markdown = r"
[[|bar]]
[[#bar]]
[[#bar|baz]]
";

        let uris = extract_markdown(markdown, true, false, true);
        assert_eq!(uris, []);
    }

    #[test]
    fn test_mdx_multiline_jsx() {
        let input = r#"<CardGroup cols={1}>
  <Card
    title="Example"
    href="https://example.com"
  >
    Some text
  </Card>
</CardGroup>"#;

        let expected = vec![RawUri {
            text: "https://example.com".to_string(),
            element: Some("card".to_string()),
            attribute: Some("href".to_string()),
            span: span(4, 11),
        }];

        let uris = extract_markdown(input, false, false, false);

        assert_eq!(uris, expected);
    }

    // Test that Markdown links inside HTML blocks are still parsed correctly.
    // pulldown_cmark parses block-level HTML tags as separate HTML blocks, so
    // Markdown content between them is processed normally.
    #[test]
    fn test_markdown_inside_html_block() {
        let input = r"<div>

[markdown link](https://example.com/markdown)

</div>

<span>[another link](https://example.com/another)</span>";

        let uris = extract_markdown(input, false, false, false);

        // Verify both Markdown links are extracted
        let expected_urls = vec![
            "https://example.com/markdown",
            "https://example.com/another",
        ];

        assert_eq!(uris.len(), 2, "Should extract both Markdown links");

        for expected_url in expected_urls {
            assert!(
                uris.iter().any(|u| u.text == expected_url),
                "Should find URL: {expected_url}"
            );
        }

        // Verify they're recognized as Markdown links (i.e. element: "a", attribute: "href")
        for uri in &uris {
            assert_eq!(uri.element, Some("a".to_string()));
            assert_eq!(uri.attribute, Some("href".to_string()));
        }
    }

    #[test]
    fn test_remove_wikilink_potholes_and_fragments() {
        let markdown = r"[[foo#bar|baz]]";
        let uris = extract_markdown(markdown, true, false, true);
        let expected = vec![RawUri {
            text: "foo".to_string(),
            element: Some("a".to_string()),
            attribute: Some("wikilink".to_string()),
            span: span(1, 3),
        }];
        assert_eq!(uris, expected);
    }
}
