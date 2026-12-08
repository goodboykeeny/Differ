//! 右键点击预览里的链接时记下的文字和地址。

use super::*;

/// 右键点击时记录的预览链接文字和可复制的地址。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownMenuLink {
    pub(super) text: std::sync::Arc<str>,
    pub(super) url: Option<String>,
}

impl MarkdownMenuLink {
    pub(super) fn at(app: &App, x: f32, y: f32) -> Option<Self> {
        let index = app.markdown_link_at(x, y)?;
        let (_, url, text) = app.hits.markdown_links.get(index)?;
        let text = text.clone()?;
        // 脚注的地址和 EPUB 的书内锚点由预览生成，只复制显示的文字。
        let footnote = url
            .strip_prefix("#fn-")
            .or_else(|| url.strip_prefix("#fnref-"))
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let book_anchor = url.starts_with('#')
            && app
                .editor
                .active()
                .is_some_and(|doc| doc.unsupported == Some(winc_editor::Unsupported::Epub));
        let url = url
            .strip_prefix(winc_preview::markdown::syntax::WIKI)
            .unwrap_or(url);
        Some(Self {
            text,
            url: (!footnote && !book_anchor).then(|| url.to_owned()),
        })
    }
}
