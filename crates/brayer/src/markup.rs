//! 把编译器生成的 SVG 建成文档里的元素。
//!
//! 只认 compiler/emit/brayer.ts 的写法:没有文本与注释,属性用单引号。框架的 `svg_mount` 不收 `style` 属性,动画的数值却要靠它传。

use brayer::ui::{Document, NodeId, Tag};

/// 拆成根元素的属性与内容。
pub(crate) fn split(svg: &'static str) -> (&'static str, &'static str) {
    svg.strip_prefix("<svg ")
        .and_then(|svg| svg.strip_suffix("</svg>"))
        .and_then(|svg| svg.split_once('>'))
        .expect("zerx-icons: 生成的 SVG 有根元素")
}

pub(crate) fn attributes(list: &'static str) -> impl Iterator<Item = (&'static str, &'static str)> {
    let mut pieces = list.split('\'');
    std::iter::from_fn(move || Some((pieces.next()?.trim().strip_suffix('=')?, pieces.next()?)))
}

/// 在 `parent` 末尾建一个元素。`scope` 加在 id 前面:同一图标出现多次时,渐变与裁剪不能引用到别的副本。
pub(crate) fn element(doc: &mut Document, parent: NodeId, tag: &str, attributes: impl IntoIterator<Item = (&'static str, &'static str)>, scope: u32) -> NodeId {
    let node = doc.create(Tag::from_name(tag).expect("zerx-icons: 框架支持生成的元素"));
    for (name, value) in attributes {
        if name == "style" {
            doc.set_style(node, value);
        } else if name == "id" {
            doc.set_attr(node, name, format!("zx{scope}-{value}"));
        } else if let Some(id) = value.strip_prefix("url(#") {
            doc.set_attr(node, name, format!("url(#zx{scope}-{id}"));
        } else {
            doc.set_attr(node, name, value);
        }
    }
    doc.append(parent, node);
    node
}

/// 在 `parent` 里依次建出 `body` 的全部元素。
pub(crate) fn append(doc: &mut Document, parent: NodeId, body: &'static str, scope: u32) {
    let mut open = vec![parent];
    for piece in body.split('<').skip(1) {
        let tag = piece.strip_suffix('>').expect("zerx-icons: 标签之间没有文本");
        if tag.starts_with('/') {
            open.pop();
            continue;
        }
        let (tag, empty) = tag.strip_suffix('/').map_or((tag, false), |tag| (tag, true));
        let (name, list) = tag.split_once(' ').unwrap_or((tag, ""));
        let node = element(doc, open[open.len() - 1], name, attributes(list), scope);
        if !empty {
            open.push(node);
        }
    }
}
