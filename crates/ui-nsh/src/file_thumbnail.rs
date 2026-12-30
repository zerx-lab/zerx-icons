//! FileThumbnail:附件缩略图,InputMessage 与 ChatMessage 共用。图片显示内容,其余画文档图标。

use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::spinner;
use crate::theme::{color, is_dark, radii};

/// 一个附件。本地文件由使用方换成 `blob:` 或 `data:` 地址后传入。
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct ThumbnailFile {
    /// 远程地址、`data:` 或 `blob:` URL。
    pub url: String,
    /// MIME 类型,`image/` 开头的显示缩略图。
    pub media_type: String,
    /// 显示与读屏用的名字。
    pub filename: Option<String>,
}

impl ThumbnailFile {
    pub(crate) fn name(&self) -> SharedString {
        match &self.filename {
            Some(name) => name.clone().into(),
            None => "Attachment".into(),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Load {
    Loading,
    Ready,
    Error,
}

/// `side` 边长,`radius` 缺省时用容器圆角减 8。
pub(crate) fn thumbnail(
    file: impl Fn() -> ThumbnailFile + Copy + 'static,
    side: impl Fn() -> f32 + Copy + 'static,
    radius: impl Fn() -> Option<f32> + Copy + 'static,
) -> View {
    let state = signal(Load::Loading);
    let url = computed(move || file().url);
    effect(move || {
        url.with(|_| ());
        untracked(|| state.set(Load::Loading));
    });
    let image_kind = computed(move || file().media_type.starts_with("image/"));
    let shows_image = move || image_kind.get() && state.get() != Load::Error;
    let corner = move || -> Length {
        px(radius().unwrap_or_else(|| (radii().container - 8.0).max(0.0))).into()
    };

    view()
        .relative()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .size(move || -> Length { px(side()).into() })
        .rounded(corner)
        .bg(color(|p| p.tint))
        .child(when(shows_image, move || {
            image(move || ImageSrc::from(url.get()))
                .absolute()
                .inset(px(0.0))
                .size_full()
                .object_fit(ResizeMode::Cover)
                .label(move || file().name())
                .on_load(move |_: &nsh_core::Size<DevicePixels>| state.set(Load::Ready))
                .on_error(move |_: &str| state.set(Load::Error))
        }))
        .child(when(
            move || shows_image() && state.get() == Load::Loading,
            || {
                view()
                    .text_color(color(|p| p.muted_foreground))
                    .label("Loading preview")
                    .child(spinner(|| 24.0))
            },
        ))
        .child(when(
            move || !shows_image(),
            move || {
                view()
                    .role(AccessibilityRole::Image)
                    .label(move || file().name())
                    .text_color(color(|p| p.muted_foreground))
                    .child(when(
                        || true,
                        move || {
                            glyph_with(Glyph::File, Some((side() * 0.35).max(16.0)), Some(1.5))
                        },
                    ))
            },
        ))
        // 内描边画在图上,不占尺寸
        .child(
            view()
                .absolute()
                .inset(px(0.0))
                .pointer_events(PointerEvents::None)
                .rounded(corner)
                .border_1()
                .border_color(|| -> AdaptiveColor {
                    rgba(if is_dark() { 0xFFFF_FF1A } else { 0x0000_001A }).into()
                }),
        )
}

/// The props of [`FileThumbnail`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FileThumbnailProps {
    /// The attachment.
    pub file: Prop<ThumbnailFile>,
    /// Side length, 80 when omitted.
    pub size: Prop<Option<f64>>,
    /// Corner radius; follows the radius setting when omitted.
    pub radius: Prop<Option<f64>>,
}

/// A square preview of an attached file.
#[component]
pub fn FileThumbnail(props: FileThumbnailProps) -> impl IntoElement {
    let FileThumbnailProps { file, size, radius } = props;
    thumbnail(
        move || file.get(),
        move || size.get().map_or(80.0, |size| size as f32),
        move || radius.get().map(|radius| radius as f32),
    )
}
