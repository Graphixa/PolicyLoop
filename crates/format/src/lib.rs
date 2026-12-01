pub mod presentation;
pub mod typst;
pub mod html;
pub mod rich;
use pulldown_cmark::{Alignment, CodeBlockKind, Event, LinkType, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Document {
    pub title: String,
    pub blocks: Vec<Block>,
}
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Block {
    Heading {
        level: u8,
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        runs: Vec<TextRun>,
    },
    Paragraph {
        text: String,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        runs: Vec<TextRun>,
    },
    List {
        start: Option<u64>,
        items: Vec<Vec<Block>>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        checks: Vec<Option<bool>>,
    },
    Code {
        language: Option<String>,
        text: String,
    },
    Image {
        path: String,
        alt: String,
    },
    Table {
        alignments: Vec<String>,
        headers: Vec<Block>,
        rows: Vec<Vec<Block>>,
    },
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct TextRun {
    text: String,
    bold: bool,
    italic: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    strike: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    code: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    link: Option<String>,
}

/// Experimental strict subset. Input is Markdown body, not YAML frontmatter.
pub fn parse(title: &str, body: &str) -> Result<Document, String> {
    if body.contains('\0') {
        return Err("Unsupported NUL character in Markdown".into());
    }
    // ponytail: block URL and email markers, including some literal uses, until
    // the native adapter can recognise and preserve GFM autolinks.
    if body.contains('@')
        || body.contains("://")
        || body
            .as_bytes()
            .windows(4)
            .any(|word| word.eq_ignore_ascii_case(b"www."))
    {
        return Err("Unsupported Markdown link or email syntax".into());
    }
    // Reserved extension syntax is not implemented by this adapter.
    if body.lines().any(|line| {
        let line = line.trim_start();
        line.starts_with(":::") || line.starts_with("{{include:")
    }) {
        return Err("Unsupported PolicyLoop directive".into());
    }
    // Reference definitions are consumed by the parser without emitting events.
    // Reject them rather than silently omitting unsupported source semantics.
    // Recognise extensions so unsupported structures cannot degrade into plain text.
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_HEADING_ATTRIBUTES;
    let parser = Parser::new_ext(body, options);
    if parser.reference_definitions().iter().next().is_some() {
        return Err("Unsupported Markdown reference definitions".into());
    }
    let (blocks, _) = parse_blocks(&mut parser.into_offset_iter().peekable(), body, 0, false)?;
    Ok(Document {
        title: title.into(),
        blocks,
    })
}

fn parse_blocks<'a>(
    events: &mut std::iter::Peekable<pulldown_cmark::OffsetIter<'a>>,
    body: &str,
    list_depth: usize,
    in_cell: bool,
) -> Result<(Vec<Block>, Option<bool>), String> {
    let mut blocks = Vec::new();
    let mut checked = None;
    let mut current: Option<(Option<u8>, Vec<TextRun>)> = in_cell.then(|| (None, Vec::new()));
    let (mut bold, mut italic, mut strike) = (0, 0, 0);
    let mut link = None;
    let mut has_link_text = false;
    while let Some((event, _)) = events.next() {
        if list_depth > 0 && matches!(event, Event::Start(Tag::List(_)) | Event::End(TagEnd::Item))
        {
            if let Some((level, runs)) = current.take() {
                blocks.push(text_block(level, runs));
            }
        }
        if list_depth > 0
            && current.is_none()
            && matches!(
                event,
                Event::Text(_)
                    | Event::Code(_)
                    | Event::SoftBreak
                    | Event::Start(
                        Tag::Strong | Tag::Emphasis | Tag::Strikethrough | Tag::Link { .. }
                    )
            )
        {
            // Tight lists omit paragraph events.
            current = Some((None, Vec::new()));
        }
        match event {
            Event::Start(Tag::Image {
                link_type: LinkType::Inline,
                dest_url,
                title,
                ..
            }) if list_depth == 0
                && !in_cell
                && title.is_empty()
                && matches!(&current, Some((None, runs)) if runs.is_empty())
                && dest_url.starts_with("assets/")
                && is_relative_path(&dest_url)
                && [".png", ".jpg", ".jpeg"]
                    .iter()
                    .any(|suffix| dest_url.ends_with(suffix)) =>
            {
                let mut alt = String::new();
                while let Some((Event::Text(_), _)) = events.peek() {
                    if let Some((Event::Text(part), _)) = events.next() {
                        alt.push_str(&part);
                    }
                }
                if !matches!(events.next(), Some((Event::End(TagEnd::Image), _)))
                    || !matches!(events.next(), Some((Event::End(TagEnd::Paragraph), _)))
                    || alt.trim().is_empty()
                {
                    return Err("Expected a standalone image with plain alternative text".into());
                }
                current = None;
                blocks.push(Block::Image {
                    path: dest_url.into_string(),
                    alt,
                });
            }
            Event::Start(Tag::Link {
                link_type: LinkType::Inline,
                dest_url,
                title,
                ..
            }) if current.is_some()
                && link.is_none()
                && title.is_empty()
                && is_document_link(&dest_url) =>
            {
                link = Some(dest_url.into_string());
                has_link_text = false;
            }
            Event::End(TagEnd::Link) if link.is_some() && has_link_text => link = None,
            Event::End(TagEnd::TableCell) if in_cell => {
                let (_, runs) = current.take().ok_or("Unexpected table cell end")?;
                return Ok((vec![text_block(None, runs)], None));
            }
            Event::Start(Tag::Table(alignments)) if list_depth == 0 && current.is_none() => {
                let width = alignments.len();
                let alignments = alignments
                    .into_iter()
                    .map(|value| {
                        match value {
                            Alignment::None => "default",
                            Alignment::Left => "left",
                            Alignment::Center => "center",
                            Alignment::Right => "right",
                        }
                        .to_string()
                    })
                    .collect();
                if !matches!(events.next(), Some((Event::Start(Tag::TableHead), _))) {
                    return Err("Missing table header".into());
                }
                let headers = parse_table_cells(events, body, TagEnd::TableHead, width)?;
                let mut rows = Vec::new();
                while matches!(events.peek(), Some((Event::Start(Tag::TableRow), _))) {
                    let (_, range) = events.next().ok_or("Missing table row")?;
                    let row = body[range].trim();
                    // Pulldown pads short rows and drops excess cells.
                    if row.contains('\\')
                        || !row.starts_with('|')
                        || !row.ends_with('|')
                        || row.bytes().filter(|byte| *byte == b'|').count() != width + 1
                    {
                        return Err("Table rows need one cell per column and boundary pipes".into());
                    }
                    rows.push(parse_table_cells(events, body, TagEnd::TableRow, width)?);
                }
                if !matches!(events.next(), Some((Event::End(TagEnd::Table), _))) {
                    return Err("Unexpected table content".into());
                }
                blocks.push(Block::Table {
                    alignments,
                    headers,
                    rows,
                });
            }
            Event::TaskListMarker(value) if list_depth > 0 && checked.is_none() => {
                checked = Some(value);
            }
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                if list_depth == 0 && current.is_none() =>
            {
                if !info
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
                {
                    return Err("Unsupported code fence info string".into());
                }
                let mut text = String::new();
                while let Some((Event::Text(_), _)) = events.peek() {
                    if let Some((Event::Text(part), _)) = events.next() {
                        text.push_str(&part);
                    }
                }
                if !matches!(events.next(), Some((Event::End(TagEnd::CodeBlock), _))) {
                    return Err("Unexpected code block content".into());
                }
                if text.ends_with('\n') {
                    text.pop();
                }
                blocks.push(Block::Code {
                    language: (!info.is_empty()).then(|| info.into_string()),
                    text,
                });
            }
            Event::Start(Tag::List(start)) if list_depth < 32 && current.is_none() => {
                let mut items = Vec::new();
                let mut checks = Vec::new();
                while matches!(events.peek(), Some((Event::Start(Tag::Item), _))) {
                    events.next();
                    let (item, checked) = parse_blocks(events, body, list_depth + 1, false)?;
                    if !matches!(item.first(), Some(Block::Paragraph { .. })) {
                        return Err("Unsupported empty or non-paragraph list item".into());
                    }
                    items.push(item);
                    checks.push(checked);
                }
                if !matches!(events.next(), Some((Event::End(TagEnd::List(_)), _))) {
                    return Err("Unexpected list content".into());
                }
                if checks.iter().all(Option::is_none) {
                    checks.clear();
                }
                blocks.push(Block::List {
                    start,
                    items,
                    checks,
                });
            }
            Event::End(TagEnd::Item) if list_depth > 0 => return Ok((blocks, checked)),
            Event::Start(Tag::Paragraph) if current.is_none() => current = Some((None, Vec::new())),
            Event::Start(Tag::Heading {
                level,
                id,
                classes,
                attrs,
            }) if current.is_none() && id.is_none() && classes.is_empty() && attrs.is_empty() => {
                current = Some((Some(level as u8), Vec::new()));
            }
            Event::Start(Tag::Strong) => bold += 1,
            Event::Start(Tag::Emphasis) => italic += 1,
            Event::Start(Tag::Strikethrough) => strike += 1,
            Event::End(TagEnd::Strong) => bold -= 1,
            Event::End(TagEnd::Emphasis) => italic -= 1,
            Event::End(TagEnd::Strikethrough) => strike -= 1,
            Event::Text(_) | Event::Code(_) | Event::SoftBreak => {
                let code = matches!(event, Event::Code(_));
                let text = match &event {
                    Event::Text(text) | Event::Code(text) => text.as_ref(),
                    _ => " ",
                };
                let (_, runs) = current.as_mut().ok_or("Text outside block")?;
                has_link_text |= link.is_some() && !text.is_empty();
                let (bold, italic, strike) = (bold > 0, italic > 0, strike > 0);
                if let Some(run) = runs.last_mut().filter(|run| {
                    (run.bold, run.italic, run.strike, run.code) == (bold, italic, strike, code)
                        && run.link == link
                }) {
                    run.text.push_str(text);
                } else {
                    runs.push(TextRun {
                        text: text.into(),
                        bold,
                        italic,
                        strike,
                        code,
                        link: link.clone(),
                    });
                }
            }
            Event::End(TagEnd::Paragraph) | Event::End(TagEnd::Heading(_)) => {
                let (level, runs) = current.take().ok_or("Unexpected block end")?;
                blocks.push(text_block(level, runs));
            }
            other => return Err(format!("Unsupported Markdown event: {other:?}")),
        }
    }
    if current.is_some() || list_depth > 0 {
        return Err("Unclosed block".into());
    }
    Ok((blocks, checked))
}

fn parse_table_cells(
    events: &mut std::iter::Peekable<pulldown_cmark::OffsetIter<'_>>,
    body: &str,
    end: TagEnd,
    width: usize,
) -> Result<Vec<Block>, String> {
    let mut cells = Vec::new();
    while matches!(events.peek(), Some((Event::Start(Tag::TableCell), _))) {
        events.next();
        let (cell, _) = parse_blocks(events, body, 0, true)?;
        cells.extend(cell);
    }
    if cells.len() != width
        || !matches!(events.next(), Some((Event::End(actual), _)) if actual == end)
    {
        return Err("Unexpected table row shape".into());
    }
    Ok(cells)
}

fn is_document_link(path: &str) -> bool {
    path.ends_with(".md") && is_relative_path(path)
}

fn is_relative_path(path: &str) -> bool {
    path.split('/').all(|segment| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    })
}

fn text_block(level: Option<u8>, mut runs: Vec<TextRun>) -> Block {
    let text = runs.iter().map(|run| run.text.as_str()).collect();
    if !runs
        .iter()
        .any(|run| run.bold || run.italic || run.strike || run.code || run.link.is_some())
    {
        runs.clear();
    }
    match level {
        Some(level) => Block::Heading { level, text, runs },
        None => Block::Paragraph { text, runs },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_unicode_and_heading_levels() {
        let doc = parse("Policy", "## Café\n\nExample – text.").unwrap();
        assert_eq!(
            doc.blocks,
            vec![
                Block::Heading {
                    level: 2,
                    text: "Café".into(),
                    runs: vec![]
                },
                Block::Paragraph {
                    text: "Example – text.".into(),
                    runs: vec![]
                }
            ]
        );
    }
    #[test]
    fn rejects_unused_reference_definitions() {
        for source in [
            "[unused]: https://example.com",
            "Paragraph\n\n[unused]: /local",
            "[used]: /local\n\n[used]",
        ] {
            assert!(parse("Policy", source).is_err(), "{source}");
        }
        assert!(parse("Policy", "Ordinary [bracketed] text.").is_ok());
    }
    #[test]
    fn rejects_bare_gfm_autolinks() {
        for source in [
            "Visit www.example.com.",
            "Visit (WWW.example.com).",
            "Visit http://example.com.",
            "Visit https://example.com.",
            "Email policy@example.com.",
        ] {
            assert_eq!(
                parse("Policy", source).unwrap_err(),
                "Unsupported Markdown link or email syntax"
            );
        }
        assert!(parse("Policy", "See example.com in the glossary.").is_ok());
    }
    #[test]
    fn rejects_unsupported_markup() {
        for source in [
            "<script>bad</script>",
            "![image](a.png)",
            "a  \nb",
            "| A | B |\n| --- | --- |\n| C | D | E |",
            "## Heading {#anchor}",
            "Text[^note]\n\n[^note]: Note",
        ] {
            assert!(parse("Policy", source).is_err(), "{source}");
        }
    }
    #[test]
    fn preserves_table_shape_alignment_and_cell_marks() {
        let source = "| Role | Duty |\n| :--- | ---: |\n| Staff | **Review** |";
        let formatted = serde_json::to_value(parse("Policy", source).unwrap()).unwrap();
        let table = &formatted["blocks"][0];
        assert_eq!(table["alignments"], serde_json::json!(["left", "right"]));
        assert_eq!(table["headers"][0]["text"], "Role");
        assert_eq!(table["rows"][0][1]["runs"][0]["text"], "Review");
        assert_eq!(table["rows"][0][1]["runs"][0]["bold"], true);
        assert!(parse("Policy", "| A | B |\n| --- | --- |\n| C |").is_err());
    }
    #[test]
    fn preserves_standalone_local_images_and_rejects_unsupported_forms() {
        let doc = parse("Policy", "![Workflow diagram](assets/diagram.png)").unwrap();
        assert_eq!(
            doc.blocks,
            vec![Block::Image {
                path: "assets/diagram.png".into(),
                alt: "Workflow diagram".into(),
            }]
        );
        for source in [
            "![Outside](assets/../diagram.png)",
            "![Missing alt](assets/diagram.svg)",
            "![](assets/diagram.png)",
            "Text ![Inside prose](assets/diagram.png)",
            "![Image](assets/diagram.png) trailing prose",
        ] {
            assert!(parse("Policy", source).is_err(), "{source}");
        }
    }
    #[test]
    fn preserves_non_default_list_start() {
        let doc = parse("Policy", "3. First\n   - Child\n4. Second").unwrap();
        assert!(
            matches!(&doc.blocks[..], [Block::List { start: Some(3), items, .. }]
            if matches!(&items[0][..], [Block::Paragraph { .. }, Block::List { start: None, .. }])
            && items.len() == 2)
        );
    }
}

#[cfg(test)]
mod parity {
    use super::*;
    #[test]
    fn matches_mixed_pdf_fixture() {
        let body = include_str!("../../../spikes/typst/example.md");
        let expected: serde_json::Value =
            serde_json::from_str(include_str!("../../../spikes/typst/example.json")).unwrap();
        let actual = parse(expected["title"].as_str().unwrap(), body).unwrap();
        assert_eq!(serde_json::to_value(actual).unwrap(), expected);
    }
    #[test]
    fn shared_editor_corpus() {
        let fixtures: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../../../tests/fixtures/semantic-parity.json"))
                .unwrap();
        for fixture in fixtures {
            let actual = parse(
                fixture["title"].as_str().unwrap(),
                fixture["body"].as_str().unwrap(),
            )
            .unwrap();
            assert_eq!(
                serde_json::to_value(actual).unwrap()["blocks"],
                fixture["blocks"]
            );
        }
    }

    #[test]
    fn rejects_shared_unsupported_corpus() {
        let fixtures: Vec<serde_json::Value> = serde_json::from_str(include_str!(
            "../../../tests/fixtures/unsupported-markdown.json"
        ))
        .unwrap();
        for fixture in fixtures {
            let name = fixture["name"].as_str().unwrap();
            let body = fixture["body"].as_str().unwrap();
            assert!(parse("Policy", body).is_err(), "Accepted {name}: {body}");
        }
    }
}

pub mod raster;
