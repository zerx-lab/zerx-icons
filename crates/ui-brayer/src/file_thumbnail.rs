//! `FileThumbnail`:附件缩略图,InputMessage 与 ChatMessage 共用。手感记录见
//! `components/input-message/craft.md` 的 A5。
//!
//! 原生端不渲染 PDF 首页:有预览图就显示它,否则是文档图标。
//!
//! ```ignore
//! let photo = Attachment::new("mountains.png", "image/png", &bytes);
//! FileThumbnail::new(photo).size(64.0).mount(doc, parent);
//! ```

use std::{
	path::Path,
	rc::Rc,
	time::UNIX_EPOCH,
};

use brayer::{
	sheet,
	ui::{Blob, Document, NodeId, Sheet, Tag, css::Property},
};

use crate::{glyphs::Glyph, theme};

const SHEET: Sheet = sheet!("file_thumbnail.css");

/// 一个附件:名称、类型、大小和预览来源(`data:` URL 或远程地址;远程地址要应用装了 URL 加载器才显示)。
///
/// 文件身份只看名称、大小和修改时间(去重、动画键都用它)。
#[derive(Clone, Debug)]
pub struct Attachment {
	name:     Rc<str>,
	mime:     Rc<str>,
	size:     u64,
	modified: u64,
	/// 预览图地址:`data:` URL 或远程地址。
	preview:  Option<Rc<str>>,
}

impl PartialEq for Attachment {
	fn eq(&self, other: &Self) -> bool {
		self.name == other.name && self.size == other.size && self.modified == other.modified
	}
}

impl Eq for Attachment {}

impl Attachment {
	/// 内存里的文件。图片类型直接用内容做预览。
	pub fn new(name: impl Into<Rc<str>>, mime: impl Into<Rc<str>>, bytes: &[u8]) -> Self {
		let mime = mime.into();
		let preview = mime.starts_with("image/").then(|| data_url(&mime, bytes));
		Self { name: name.into(), mime, size: bytes.len() as u64, modified: 0, preview }
	}

	/// 磁盘上的文件(桌面端拖入);读不到内容时返回 `None`。只有图片会读进内存。
	pub fn from_path(path: impl AsRef<Path>) -> Option<Self> {
		let path = path.as_ref();
		let meta = std::fs::metadata(path).ok().filter(std::fs::Metadata::is_file)?;
		let name = path.file_name()?.to_string_lossy().into_owned();
		let mime = mime_of(&name);
		let preview = if mime.starts_with("image/") {
			Some(data_url(mime, &std::fs::read(path).ok()?))
		} else {
			None
		};
		let modified = meta
			.modified()
			.ok()
			.and_then(|time| time.duration_since(UNIX_EPOCH).ok())
			.map_or(0, |since| since.as_millis() as u64);
		Some(Self { name: name.into(), mime: mime.into(), size: meta.len(), modified, preview })
	}

	/// 网页端选中或拖入的文件内容。
	pub fn from_blob(blob: &Blob) -> Self {
		let mime = if blob.mime.is_empty() { mime_of(&blob.name) } else { &blob.mime };
		Self::new(blob.name.as_str(), mime, &blob.bytes)
	}

	/// 远程文件。图片按地址显示,其他类型只有文档图标。
	pub fn remote(name: impl Into<Rc<str>>, mime: impl Into<Rc<str>>, url: impl Into<Rc<str>>) -> Self {
		let mime = mime.into();
		let url = url.into();
		let preview = mime.starts_with("image/").then_some(url);
		Self { name: name.into(), mime, size: 0, modified: 0, preview }
	}

	/// 修改时间(毫秒),参与文件身份。
	#[must_use]
	pub fn modified_at(mut self, ms: u64) -> Self {
		self.modified = ms;
		self
	}

	/// 另给一张预览图(比如 PDF 首页),`data:` URL 或远程地址。
	#[must_use]
	pub fn preview(mut self, url: impl Into<Rc<str>>) -> Self {
		self.preview = Some(url.into());
		self
	}

	pub fn name(&self) -> &str {
		&self.name
	}

	pub fn mime(&self) -> &str {
		&self.mime
	}

	/// 字节数;远程文件是 0。
	pub fn size(&self) -> u64 {
		self.size
	}

	pub fn modified(&self) -> u64 {
		self.modified
	}
}

/// (扩展名, MIME)。
pub(crate) const TYPES: [(&str, &str); 14] = [
	("png", "image/png"),
	("jpg", "image/jpeg"),
	("jpeg", "image/jpeg"),
	("gif", "image/gif"),
	("webp", "image/webp"),
	("svg", "image/svg+xml"),
	("bmp", "image/bmp"),
	("tiff", "image/tiff"),
	("pdf", "application/pdf"),
	("txt", "text/plain"),
	("md", "text/markdown"),
	("json", "application/json"),
	("csv", "text/csv"),
	("zip", "application/zip"),
];

/// 按扩展名猜 MIME;认不出返回空串。
pub fn mime_of(name: &str) -> &'static str {
	let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
	TYPES
		.iter()
		.find(|(known, _)| extension.eq_ignore_ascii_case(known))
		.map_or("", |&(_, mime)| mime)
}

fn data_url(mime: &str, bytes: &[u8]) -> Rc<str> {
	const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
	let mut url = String::with_capacity(mime.len() + 13 + bytes.len().div_ceil(3) * 4);
	url.push_str("data:");
	url.push_str(mime);
	url.push_str(";base64,");
	for chunk in bytes.chunks(3) {
		let n = chunk
			.iter()
			.enumerate()
			.fold(0_u32, |n, (i, &b)| n | u32::from(b) << (16 - 8 * i));
		for i in 0..4 {
			url.push(if i <= chunk.len() { TABLE[(n >> (18 - 6 * i)) as usize & 63] as char } else { '=' });
		}
	}
	url.into()
}

/// 附件缩略图。
#[must_use = "调用 `mount` 才会显示"]
#[derive(Clone)]
pub struct FileThumbnail {
	file:   Attachment,
	size:   Option<f32>,
	radius: Option<f32>,
}

impl FileThumbnail {
	pub fn new(file: Attachment) -> Self {
		Self { file, size: None, radius: None }
	}

	/// 边长(px);不设时由所在组件决定,默认 80。
	pub fn size(mut self, size: f32) -> Self {
		self.size = Some(size);
		self
	}

	/// 嵌套场景下指定圆角(px)。
	pub fn radius(mut self, radius: f32) -> Self {
		self.radius = Some(radius);
		self
	}

	pub fn mount(self, doc: &mut Document, parent: NodeId) -> NodeId {
		theme::use_sheet(doc, &SHEET);
		let root = doc.create(Tag::Div);
		doc.add_class(root, "zx-file-thumbnail");
		let kind = if self.file.mime.starts_with("image/") { "image" } else { "file" };
		doc.set_attr(root, "data-kind", kind);
		let mut style = doc.style(root);
		if let Some(size) = self.size {
			style.var("--zx-thumb-size", &format!("{size}px"));
		}
		if let Some(radius) = self.radius {
			style.var("--zx-thumb-radius", &format!("{radius}px"));
		}
		doc.append(parent, root);
		match &self.file.preview {
			Some(url) => {
				// 框架的 `<img>` 不加载地址,CSS `url()` 才会。
				let image = doc.create(Tag::Div);
				doc.set_attr(image, "data-part", "image");
				doc.set_attr(image, "role", "img");
				doc.set_attr(image, "aria-label", self.file.name.to_string());
				let escaped = url.replace('\\', "\\\\").replace('"', "\\\"").replace(['\n', '\r'], "");
				doc.style(image)
					.text(Property::BackgroundImage, &format!("url(\"{escaped}\")"));
				doc.append(root, image);
			},
			None => {
				let fallback = doc.create(Tag::Span);
				doc.set_attr(fallback, "data-part", "fallback");
				doc.set_attr(fallback, "role", "img");
				doc.set_attr(fallback, "aria-label", self.file.name.to_string());
				doc.append(root, fallback);
				Glyph::File.mount(doc, fallback);
			},
		}
		root
	}
}
