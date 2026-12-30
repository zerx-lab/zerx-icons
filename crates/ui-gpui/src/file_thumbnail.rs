//! `FileThumbnail`:附件缩略图,InputMessage 与 ChatMessage 共用。手感记录见
//! `components/input-message/craft.md` 的 A5。
//!
//! 原生端不渲染 PDF 首页:有自带预览图就显示它,否则是文档图标。
//!
//! ```ignore
//! let photo = Attachment::new("mountains.png", "image/png", bytes);
//! FileThumbnail::new("photo", photo).size(px(64.))
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, UNIX_EPOCH};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Bounds, ElementId, Hsla, Image, ImageFormat, ImageSource, ObjectFit, PathBuilder, Pixels,
    Role, SharedString, SharedUri, Window, canvas, div, img, point, px,
};

use crate::glyphs::{Glyph, glyph};
use crate::theme::{ActiveZx as _, color, color_alpha};
use crate::tokens::Timing;

#[derive(Clone, Debug)]
enum Preview {
    None,
    Image(Arc<Image>),
    Path(Arc<Path>),
    Url(SharedUri),
}

/// 一个附件:名称、类型、大小和预览来源。
///
/// 文件身份只看名称、大小和修改时间(去重、动画键都用它)。
#[derive(Clone, Debug)]
pub struct Attachment {
    name: SharedString,
    mime: SharedString,
    size: u64,
    modified: u64,
    path: Option<Arc<Path>>,
    preview: Preview,
}

impl PartialEq for Attachment {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.size == other.size && self.modified == other.modified
    }
}

impl Eq for Attachment {}

/// 按扩展名猜 MIME;认不出返回空串。
fn mime_of(name: &str) -> &'static str {
    let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
    const TYPES: [(&str, &str); 14] = [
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
    TYPES
        .iter()
        .find(|(known, _)| extension.eq_ignore_ascii_case(known))
        .map_or("", |&(_, mime)| mime)
}

impl Attachment {
    /// 内存里的文件。图片类型直接用内容做预览。
    pub fn new(
        name: impl Into<SharedString>,
        mime: impl Into<SharedString>,
        bytes: Vec<u8>,
    ) -> Self {
        let mime = mime.into();
        let size = bytes.len() as u64;
        let preview = ImageFormat::from_mime_type(&mime)
            .map_or(Preview::None, |format| {
                Preview::Image(Arc::new(Image::from_bytes(format, bytes)))
            });
        Self {
            name: name.into(),
            mime,
            size,
            modified: 0,
            path: None,
            preview,
        }
    }

    /// 磁盘上的文件;读不到元数据时返回 `None`。
    pub fn from_path(path: impl Into<PathBuf>) -> Option<Self> {
        let path: Arc<Path> = path.into().into();
        let meta = std::fs::metadata(&path).ok().filter(std::fs::Metadata::is_file)?;
        let name = SharedString::from(path.file_name()?.to_string_lossy().into_owned());
        let mime = mime_of(&name);
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |since| since.as_millis() as u64);
        Some(Self {
            preview: if mime.starts_with("image/") {
                Preview::Path(path.clone())
            } else {
                Preview::None
            },
            name,
            mime: mime.into(),
            size: meta.len(),
            modified,
            path: Some(path),
        })
    }

    /// 远程文件。图片按地址显示,其他类型只有文档图标。
    pub fn remote(
        name: impl Into<SharedString>,
        mime: impl Into<SharedString>,
        url: impl Into<SharedUri>,
    ) -> Self {
        let mime = mime.into();
        Self {
            preview: if mime.starts_with("image/") {
                Preview::Url(url.into())
            } else {
                Preview::None
            },
            name: name.into(),
            mime,
            size: 0,
            modified: 0,
            path: None,
        }
    }

    /// 文件自带的预览图(如 PDF 首页)。
    pub fn preview(mut self, image: Arc<Image>) -> Self {
        self.preview = Preview::Image(image);
        self
    }

    pub fn name(&self) -> &SharedString {
        &self.name
    }

    pub fn mime(&self) -> &str {
        &self.mime
    }

    pub fn len(&self) -> u64 {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// 从磁盘添加的文件的路径。
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// 文件身份,不含下标。
    pub(crate) fn key(&self) -> SharedString {
        format!("{}:{}:{}", self.name, self.size, self.modified).into()
    }

    fn source(&self) -> Option<ImageSource> {
        match &self.preview {
            Preview::None => None,
            Preview::Image(image) => Some(image.clone().into()),
            Preview::Path(path) => Some(path.clone().into()),
            Preview::Url(url) => Some(url.clone().into()),
        }
    }
}

fn document(side: f32, tone: Hsla) -> gpui_kit::Div {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_color(tone)
        .child(glyph(Glyph::File).size(px((side * 0.4).min(24.0))))
}

/// 等待预览的圆环:底圈 `border`,四分之一 `muted-foreground`,1s 一圈。
#[derive(IntoElement)]
struct Ring {
    name: SharedString,
}

impl RenderOnce for Ring {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let started =
            window.use_keyed_state("zx-thumb-ring", cx, |_, cx| cx.background_executor().now());
        let turn = if cx.reduce_motion() {
            0.0
        } else {
            window.request_animation_frame();
            let elapsed: Duration = cx
                .background_executor()
                .now()
                .saturating_duration_since(*started.read(cx));
            elapsed.as_secs_f32() / Timing::LOOP_SPIN.duration.as_secs_f32()
        };
        let colors = cx.zx().colors();
        let (track, head) = (color(colors.border), color(colors.muted_foreground));
        div()
            .id("zx-thumb-loading")
            .test_support()
            .role(Role::Status)
            .aria_label(format!("Loading preview of {}", self.name))
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, _| {
                        paint_arc(bounds, 0.0, 1.0, track, window);
                        paint_arc(bounds, turn - 0.375, 0.25, head, window);
                    },
                )
                .size(px(24.)),
            )
    }
}

/// 从 `start`(圈)起画 `sweep`(圈)的 2px 圆弧。
fn paint_arc(bounds: Bounds<Pixels>, start: f32, sweep: f32, tone: Hsla, window: &mut Window) {
    let radius = f32::from(bounds.size.width) / 2.0 - 1.0;
    let center = bounds.center();
    let at = |turn: f32| {
        let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
        center + point(px(radius * cos), px(radius * sin))
    };
    let steps = (sweep * 48.0).ceil() as usize;
    let mut path = PathBuilder::stroke(px(2.));
    path.move_to(at(start));
    for step in 1..=steps {
        path.line_to(at(start + sweep * step as f32 / steps as f32));
    }
    if let Ok(path) = path.build() {
        window.paint_path(path, tone);
    }
}

/// 方形缩略图。`id` 在同一层级里唯一。
#[derive(IntoElement)]
pub struct FileThumbnail {
    id: ElementId,
    file: Attachment,
    size: Pixels,
    radius: Option<Pixels>,
}

impl FileThumbnail {
    pub fn new(id: impl Into<ElementId>, file: Attachment) -> Self {
        Self {
            id: id.into(),
            file,
            size: px(80.),
            radius: None,
        }
    }

    /// 边长,默认 80。
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }

    /// 嵌套场景指定圆角;默认 `radius-container - 8`。
    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = Some(radius);
        self
    }
}

impl RenderOnce for FileThumbnail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = cx.zx().colors();
        let tint = color(colors.tint);
        let tone = color(colors.muted_foreground);
        let edge = color_alpha(if cx.zx().is_dark() { 0xFFFFFFFF } else { 0x000000FF }, 0.1);
        let radius = self
            .radius
            .unwrap_or_else(|| px((cx.zx().radii().container - 8.0).max(0.0)));
        let side = f32::from(self.size);
        let name = self.file.name.clone();
        let picture = self.file.source().map(|source| {
            let loading = name.clone();
            img(source)
                .size_full()
                .object_fit(ObjectFit::Cover)
                .rounded(radius)
                .with_loading(move || {
                    Ring {
                        name: loading.clone(),
                    }
                    .into_any_element()
                })
                .with_fallback(move || document(side, tone).into_any_element())
        });
        let selector = name.clone();
        div()
            .id(self.id)
            .test_support()
            .debug_selector(move || format!("zx-thumb-{selector}"))
            .role(Role::Image)
            .aria_label(name)
            .relative()
            .flex_none()
            .size(self.size)
            .rounded(radius)
            .bg(tint)
            .overflow_hidden()
            .map(|frame| match picture {
                Some(picture) => frame.child(picture),
                None => frame.child(document(side, tone)),
            })
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border_1()
                    .border_color(edge),
            )
    }
}
