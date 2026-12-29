// 由 compiler/emit/gpui.ts 生成,不要手改。
use crate::icon::Badge;

/// 状态徽标,给 `ZerxIcon::badge()`。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZerxBadge;

#[allow(non_upper_case_globals)]
impl ZerxBadge {
    /// `plus`:新增
    pub const Plus: Badge = Badge { name: "plus", color: "#008E5A", glyph: "M16.75 16.75L16.75 15.75A0.75 0.75 0 0 1 18.25 15.75L18.25 16.75L19.25 16.75A0.75 0.75 0 0 1 19.25 18.25L18.25 18.25L18.25 19.25A0.75 0.75 0 0 1 16.75 19.25L16.75 18.25L15.75 18.25A0.75 0.75 0 0 1 15.75 16.75z" };
    /// `minus`:移除
    pub const Minus: Badge = Badge { name: "minus", color: "#D62B31", glyph: "M15.75 16.75h3.5a.75 .75 0 0 1 0 1.5h-3.5a.75 .75 0 0 1 0-1.5z" };
    /// `check`:完成
    pub const Check: Badge = Badge { name: "check", color: "#008E5A", glyph: "M16.13 17.12L16.92 17.91L18.84 15.8A0.75 0.75 0 0 1 19.96 16.8L17.51 19.5A0.75 0.75 0 0 1 16.42 19.53L15.07 18.18A0.75 0.75 0 0 1 16.13 17.12z" };
    /// `x`:失败
    pub const X: Badge = Badge { name: "x", color: "#D62B31", glyph: "M17.5 16.44L18.21 15.73A0.75 0.75 0 0 1 19.27 16.79L18.56 17.5L19.27 18.21A0.75 0.75 0 0 1 18.21 19.27L17.5 18.56L16.79 19.27A0.75 0.75 0 0 1 15.73 18.21L16.44 17.5L15.73 16.79A0.75 0.75 0 0 1 16.79 15.73z" };
    /// `alert`:警告
    pub const Alert: Badge = Badge { name: "alert", color: "#A86601", glyph: "M16.75 15.45a.75 .75 0 0 1 1.5 0V17.6a.75 .75 0 0 1-1.5 0zM16.65 19.6a0.85 0.85 0 1 0 1.7 0a0.85 0.85 0 1 0 -1.7 0z" };
    /// `info`:信息
    pub const Info: Badge = Badge { name: "info", color: "#0280B8", glyph: "M16.65 15.4a0.85 0.85 0 1 0 1.7 0a0.85 0.85 0 1 0 -1.7 0zM16.75 17.4a.75 .75 0 0 1 1.5 0V19.55a.75 .75 0 0 1-1.5 0z" };
    /// `up`:上传
    pub const Up: Badge = Badge { name: "up", color: "#1B6FED", glyph: "M16.75 20.1L18.25 20.1L18.25 17.4L19.9 17.4L17.5 14.75L15.1 17.4L16.75 17.4z" };
    /// `down`:下载
    pub const Down: Badge = Badge { name: "down", color: "#1B6FED", glyph: "M16.75 14.9L18.25 14.9L18.25 17.6L19.9 17.6L17.5 20.25L15.1 17.6L16.75 17.6z" };
    /// `star`:收藏
    pub const Star: Badge = Badge { name: "star", color: "#A86601", glyph: "M17.5 14.75L18.23 16.64L20.26 16.75L18.69 18.04L19.2 20L17.5 18.9L15.8 20L16.31 18.04L14.74 16.75L16.77 16.64z" };
    /// `lock`:锁定
    pub const Lock: Badge = Badge { name: "lock", color: "#677897", glyph: "M15.5 17.1h.45v-.7a1.55 1.55 0 0 1 3.1 0v.7h.45v2.3a.5 .5 0 0 1-.5 .5h-3a.5 .5 0 0 1-.5-.5zM16.85 17.1h1.3v-.7a.65 .65 0 0 0-1.3 0z" };
}
