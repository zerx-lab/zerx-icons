//! 附件:类型过滤与去重、各来源的文件换成 `data:` 地址、缩略图那一排。

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;

use nsh_base::button as base_button;
use nsh_core::element::{FileDropEvent, os, pick_files};
use nsh_core::file_dialog::FileFilter;
use nsh_core::picker::{FilePickRequest, PickedFile, PickedStatus};
use nsh_core::platform::Os;
use nsh_core::platform::clipboard::data_uri;
use nsh_core::TransformKind;
use nsh_core::prelude::*;

use super::region::{Exiting, region};
use crate::button::ring;
use crate::file_thumbnail::{ThumbnailFile, thumbnail};
use crate::glyphs::{Glyph, glyph_with};
use crate::primitives::{Tier, layout, travel};
use crate::theme::{radii, reduced_motion};
use crate::tooltip::{TooltipSide, tooltip, tooltip_group};

pub(super) const ACCEPT: &str = "image/png,image/jpeg,application/pdf";
/// 缩略图进出时的缩放。
const TILE_SCALE: f32 = 0.9;

/// `accept` 为空或含 `*/*` 收任意;`type/*` 按前缀;`.ext` 按扩展名;其余按 MIME 全等。
pub(super) fn accepts(name: &str, mime: &str, accept: &str) -> bool {
    if accept.trim().is_empty() {
        return true;
    }
    accept.split(',').any(|rule| {
        let rule = rule.trim();
        if rule == "*/*" {
            true
        } else if let Some(kind) = rule.strip_suffix('*').filter(|kind| kind.ends_with('/')) {
            mime.get(..kind.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(kind))
        } else if rule.starts_with('.') {
            name.len()
                .checked_sub(rule.len())
                .and_then(|at| name.get(at..))
                .is_some_and(|tail| tail.eq_ignore_ascii_case(rule))
        } else {
            !rule.is_empty() && mime.eq_ignore_ascii_case(rule)
        }
    })
}

/// 同一个文件:名字与内容一样。`data:` 地址可能很长,只取它的长度和哈希。
pub(super) fn file_key(file: &ThumbnailFile) -> SharedString {
    let mut hasher = DefaultHasher::new();
    file.url.hash(&mut hasher);
    format!(
        "{}:{}:{:x}",
        file.name(),
        file.url.len(),
        hasher.finish()
    )
    .into()
}

/// 把 `added` 接到 `files` 后面:过滤类型、去重、按上限截断。没有变化时返回 `None`。
pub(super) fn merge_files(
    files: &[ThumbnailFile],
    added: Vec<ThumbnailFile>,
    accept: &str,
    narrowed: Option<&str>,
    max: Option<u32>,
) -> Option<Vec<ThumbnailFile>> {
    let mut seen: Vec<SharedString> = files.iter().map(file_key).collect();
    let mut next = files.to_vec();
    for file in added {
        let name = file.name();
        let allowed = accepts(&name, &file.media_type, accept)
            && narrowed.is_none_or(|narrowed| accepts(&name, &file.media_type, narrowed));
        let key = file_key(&file);
        if allowed && !seen.contains(&key) {
            seen.push(key);
            next.push(file);
        }
    }
    if let Some(max) = max {
        next.truncate(max as usize);
    }
    (next.len() != files.len()).then_some(next)
}

fn from_bytes(name: String, mime: String, bytes: &[u8]) -> ThumbnailFile {
    ThumbnailFile {
        url: data_uri(&mime, bytes),
        media_type: mime,
        filename: Some(name),
    }
}

fn from_picked(files: Vec<PickedFile>) -> Vec<ThumbnailFile> {
    files
        .into_iter()
        .filter(|file| file.status == PickedStatus::Read)
        .map(|file| from_bytes(file.name, file.mime, file.data.bytes()))
        .collect()
}

/// 粘贴进文本框的文件。
pub(super) fn from_paste(paste: &nsh_core::PasteEvent) -> Vec<ThumbnailFile> {
    paste
        .files
        .iter()
        .map(|file| from_bytes(file.name.clone(), file.mime.clone(), &file.data))
        .collect()
}

/// 拖入的文件:给内容的平台(web)换成 `data:` 地址,给路径的平台直接用 `file:` 地址。
pub(super) fn from_drop(event: &FileDropEvent) -> Vec<ThumbnailFile> {
    let mut files = from_picked(event.files.clone());
    files.extend(event.uris.iter().zip(&event.mime_types).map(|(uri, mime)| {
        ThumbnailFile {
            url: uri.clone(),
            media_type: mime.clone(),
            filename: Some(uri_name(uri)),
        }
    }));
    files
}

/// `file:` 地址最后一段,百分号编码解开。
fn uri_name(uri: &str) -> String {
    let tail = uri.trim_end_matches('/').rsplit('/').next().unwrap_or(uri);
    let mut bytes = Vec::with_capacity(tail.len());
    let mut rest = tail.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let hex = (first == b'%')
            .then(|| after.get(..2))
            .flatten()
            .and_then(|pair| std::str::from_utf8(pair).ok())
            .and_then(|pair| u8::from_str_radix(pair, 16).ok());
        match hex {
            Some(byte) => {
                bytes.push(byte);
                rest = &after[2..];
            }
            None => {
                bytes.push(first);
                rest = after;
            }
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// 选择器里列的扩展名。过滤是提示,选回来的文件仍按 `accept` 再筛一遍。
fn extensions(accept: &str) -> Vec<&str> {
    accept
        .split(',')
        .flat_map(|rule| {
            let rule = rule.trim();
            match rule {
                "image/png" => vec!["png"],
                "image/jpeg" => vec!["jpg", "jpeg"],
                "image/gif" => vec!["gif"],
                "image/webp" => vec!["webp"],
                "image/*" => vec!["png", "jpg", "jpeg", "gif", "webp"],
                "application/pdf" => vec!["pdf"],
                "text/plain" => vec!["txt"],
                _ => rule.strip_prefix('.').into_iter().collect(),
            }
        })
        .collect()
}

/// 打开系统的文件选择框;取消时不回调。
pub(super) fn pick(multiple: bool, accept: &str, picked: impl FnOnce(Vec<ThumbnailFile>) + 'static) {
    let mut request = FilePickRequest::new(multiple, 0);
    let listed = extensions(accept);
    if !listed.is_empty() {
        request = request.filter(FileFilter::new("Files", listed));
    }
    // 在事件处理里发起请求(web 要求在用户手势内打开),任务里只等结果
    let answer = pick_files(request);
    spawn(async move {
        let files = from_picked(answer.await);
        if !files.is_empty() {
            picked(files);
        }
    });
}

/// 缩略图那一排,带各自的移除徽章。`remove` 收到被点的文件键。
pub(super) fn attachments(
    files: impl Fn() -> Vec<ThumbnailFile> + Copy + 'static,
    side: impl Fn() -> f32 + Copy + 'static,
    remove: Rc<dyn Fn(&str)>,
    focus_field: Rc<dyn Fn()>,
) -> impl IntoElement {
    let shown = Exiting::new(move || {
        files()
            .into_iter()
            .map(|file| (file_key(&file), file))
            .collect()
    });
    // 各缩略图的移除按钮,删掉后焦点要交给邻居
    let badges = stored(HashMap::<SharedString, ElementRef>::new());
    let remove: Rc<dyn Fn(&str)> = Rc::new(move |key: &str| {
        let (next, badge) = shown.entries.with_untracked(|entries| {
            let kept: Vec<&SharedString> = entries
                .iter()
                .filter(|entry| !entry.leaving)
                .map(|entry| &entry.key)
                .collect();
            let at = kept.iter().position(|kept| **kept == *key).unwrap_or(0);
            let next = kept
                .get(at + 1)
                .or_else(|| at.checked_sub(1).and_then(|at| kept.get(at)))
                .map(|key| (*key).clone());
            let badge = next
                .as_ref()
                .and_then(|next| badges.with(|badges| badges.get(next).copied()));
            (next, badge)
        });
        match (next, badge) {
            (Some(_), Some(badge)) => badge.focus(),
            _ => focus_field(),
        }
        remove(key);
    });
    region(
        move || files().is_empty() == false,
        true,
        |outer| outer,
        move || {
            let remove = remove.clone();
            tooltip_group().child(
                layout()
                    .items(move || shown.items())
                    .render(move |key: &SharedString| tile(shown, key.clone(), side, badges, remove.clone()))
                    .on_exit(move |key: &SharedString| {
                        badges.with(|badges| badges.remove(key));
                        shown.exited(key);
                    })
                    .flex_row()
                    .flex_wrap()
                    .gap(px(8.0))
                    .pb(px(4.0)),
            )
        },
    )
}

fn tile(
    shown: Exiting<ThumbnailFile>,
    key: SharedString,
    side: impl Fn() -> f32 + Copy + 'static,
    badges: Stored<HashMap<SharedString, ElementRef>>,
    remove: Rc<dyn Fn(&str)>,
) -> impl IntoElement {
    let id = key.clone();
    let entry = computed(move || shown.get(&id));
    let leaving = computed(move || entry.get().is_none_or(|entry| entry.leaving));
    let file = computed(move || entry.get().map(|entry| entry.item).unwrap_or_default());
    // 首次挂载就在的不播进场
    let fresh = shown.entries.with_untracked(|entries| entries.len() > 0) && !reduced_motion();
    let scale = animated_value(if fresh { TILE_SCALE } else { 1.0 });
    effect(move || {
        let to = if leaving.get() { TILE_SCALE } else { 1.0 };
        travel(&scale, to, Tier::Fast);
    });
    let badge = element_ref();
    badges.with(|badges| badges.insert(key.clone(), badge));
    let hovered = signal(false);
    let focused = signal(false);
    badge.on_focus_in(move || focused.set(true));
    badge.on_focus_out(move || focused.set(false));
    let touch = matches!(os(), Os::Ios | Os::Android);
    let label = move || SharedString::from(format!("Remove {}", file.with(ThumbnailFile::name)));
    view()
        .relative()
        .cursor(Cursor::Default)
        .bind_transform(TransformKind::Scale, &scale)
        .on_mouse_enter(move |event: &MouseEvent| {
            if event.pointer_type != PointerType::Touch {
                hovered.set(true);
            }
        })
        .on_mouse_leave(move |_: &MouseEvent| hovered.set(false))
        .child(thumbnail(
            move || file.get(),
            side,
            || Some((radii().container - 8.0).max(0.0)),
        ))
        .child(
            view()
                .absolute()
                .top(px(4.0))
                .end(px(4.0))
                .opacity(move || {
                    if touch || hovered.get() || focused.get() {
                        1.0_f32
                    } else {
                        0.0_f32
                    }
                })
                .transition_opacity()
                .child(
                    tooltip().content("Remove").side(TooltipSide::Top).child(
                        base_button()
                            .element_ref(&badge)
                            .w(px(20.0))
                            .h(px(20.0))
                            .hit_slop(EdgeInsets::all(px(6.0)))
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgba(0x0000_00E6))
                            .text_color(rgba(0xFFFF_FFFF))
                            .cursor(Cursor::Pointer)
                            .focus_visible(ring)
                            .accessibility_label(label)
                            .on_press(move || remove(&key))
                            .child(glyph_with(Glyph::Close, Some(12.0), Some(2.0))),
                    ),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str, mime: &str) -> ThumbnailFile {
        ThumbnailFile {
            url: format!("data:{mime};base64,{name}"),
            media_type: mime.into(),
            filename: Some(name.into()),
        }
    }

    fn names(files: Option<Vec<ThumbnailFile>>) -> Vec<String> {
        files
            .unwrap_or_default()
            .into_iter()
            .filter_map(|file| file.filename)
            .collect()
    }

    #[test]
    fn input_message_accept_dedupe_and_maxfiles() {
        let png = file("a.PNG", "image/png");
        let pdf = file("b.pdf", "application/pdf");
        let txt = file("c.txt", "text/plain");
        let all = vec![png.clone(), pdf.clone(), txt.clone(), png.clone()];
        assert_eq!(
            names(merge_files(&[], all.clone(), ACCEPT, None, None)),
            ["a.PNG", "b.pdf"]
        );
        assert_eq!(
            names(merge_files(&[], all.clone(), "image/*, .TXT", None, None)),
            ["a.PNG", "c.txt"]
        );
        assert_eq!(
            names(merge_files(&[], all.clone(), "", Some("application/pdf"), None)),
            ["b.pdf"]
        );
        assert_eq!(names(merge_files(&[], all, "*/*", None, Some(1))), ["a.PNG"]);
        // 只有已经在里面的文件:没有变化
        assert!(merge_files(&[png.clone()], vec![png], ACCEPT, None, None).is_none());
    }

    #[test]
    fn dropped_uri_names_are_decoded() {
        assert_eq!(uri_name("file:///tmp/a%20b%E2%82%AC.png"), "a b€.png");
        assert_eq!(uri_name("file:///tmp/100%.png"), "100%.png");
    }
}
