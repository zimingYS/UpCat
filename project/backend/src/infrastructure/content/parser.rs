//! 文本文档解析器（TXT / Markdown）。
//!
//! PDF 解析依赖尚未授权（KI-D4），因此 PDF 分支显式返回 `Unsupported`，不冒充成功。
//! 编码按严格 UTF-8 解码，失败返回 `Corrupt`，不静默乱码。

use async_trait::async_trait;

use crate::domain::knowledge::{
    DetectedFileType, ParsedBlock, ParsedDocument, detect_article_no, detect_markdown_heading,
};
use crate::domain::ports::{DocumentParser, ParseError};

/// TXT/MD 解析器。
#[derive(Debug, Clone, Copy, Default)]
pub struct TextDocumentParser;

#[async_trait]
impl DocumentParser for TextDocumentParser {
    async fn parse(
        &self,
        bytes: &[u8],
        kind: DetectedFileType,
    ) -> Result<ParsedDocument, ParseError> {
        match kind {
            DetectedFileType::Pdf => Err(ParseError::Unsupported),
            DetectedFileType::Txt | DetectedFileType::Md => parse_text(bytes),
        }
    }
}

fn parse_text(bytes: &[u8]) -> Result<ParsedDocument, ParseError> {
    let text = std::str::from_utf8(bytes).map_err(|_| ParseError::Corrupt)?;
    if text.trim().is_empty() {
        return Err(ParseError::Empty);
    }

    let mut blocks = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if let Some((level, heading)) = detect_markdown_heading(line) {
            blocks.push(ParsedBlock {
                text: trimmed.to_string(),
                heading_level: Some(level),
                heading_text: Some(heading),
                article_no: detect_article_no(trimmed),
                page_no: None,
            });
        } else {
            blocks.push(ParsedBlock {
                text: trimmed.to_string(),
                heading_level: None,
                heading_text: None,
                article_no: detect_article_no(trimmed),
                page_no: None,
            });
        }
    }

    if blocks.is_empty() {
        return Err(ParseError::Empty);
    }

    Ok(ParsedDocument {
        blocks,
        page_count: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn parses_utf8_markdown_with_headings_and_articles() {
        let input = "# 第三章 学籍\n第十二条 学生申请缓考须在考前提交。\n";
        let doc = TextDocumentParser
            .parse(input.as_bytes(), DetectedFileType::Md)
            .await
            .expect("parse");
        assert_eq!(doc.blocks.len(), 2);
        assert_eq!(doc.blocks[0].heading_level, Some(1));
        assert_eq!(doc.blocks[1].article_no.as_deref(), Some("第十二条"));
    }

    #[tokio::test]
    async fn rejects_empty_and_invalid_utf8() {
        assert_eq!(
            TextDocumentParser
                .parse(b"   \n", DetectedFileType::Txt)
                .await,
            Err(ParseError::Empty)
        );
        assert_eq!(
            TextDocumentParser
                .parse(&[0xff, 0xfe, 0x00], DetectedFileType::Txt)
                .await,
            Err(ParseError::Corrupt)
        );
    }

    #[tokio::test]
    async fn pdf_is_explicitly_unsupported() {
        assert_eq!(
            TextDocumentParser
                .parse(b"%PDF-1.7", DetectedFileType::Pdf)
                .await,
            Err(ParseError::Unsupported)
        );
    }
}
