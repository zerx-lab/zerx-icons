use gpui_kit::{
    component::{ActiveTheme, Icon, button::Button},
    *,
};
use zerx_icons_gpui::{
    Art, BadgeTone, Effect, EffectIcon, MotionIcon, ZerxAssets, ZerxBadge, ZerxColor, ZerxColorMotion, ZerxDuotone, ZerxDuotoneMotion,
    ZerxEffect, ZerxIcon, ZerxLine, ZerxLineMotion, ZerxSolid, ZerxSolidMotion,
};

pub const SIZE: Size<Pixels> = size(px(760.0), px(860.0));

/// `Icon` 与 `Button::icon()` 按路径取图形,用到的图标在这里登记;`ZerxIcon` 不需要。
pub fn assets() -> impl AssetSource {
    ZerxAssets::new(&[ZerxLine::Folder, ZerxSolid::Folder, ZerxDuotone::Folder, ZerxLine::FileCheck]).fallback(gpui_kit::assets::Assets)
}

/// 每种风格各一个 hold、spin、nudge、draw。
const MOTIONS: [(&str, [MotionIcon; 4]); 4] = [
    ("line", [ZerxLineMotion::Folder, ZerxLineMotion::FileDisc, ZerxLineMotion::FileApk, ZerxLineMotion::FileCheck]),
    ("solid", [ZerxSolidMotion::Folder, ZerxSolidMotion::FileDisc, ZerxSolidMotion::FileApk, ZerxSolidMotion::FileCheck]),
    ("duotone", [ZerxDuotoneMotion::Folder, ZerxDuotoneMotion::FileDisc, ZerxDuotoneMotion::FileApk, ZerxDuotoneMotion::FileCheck]),
    ("color", [ZerxColorMotion::Folder, ZerxColorMotion::FileDisc, ZerxColorMotion::FileApk, ZerxColorMotion::FileCheck]),
];

const EFFECTS: [(&str, &[Effect]); 3] = [
    (
        "材质",
        &[
            ZerxEffect::Bubble,
            ZerxEffect::GlassOrb,
            ZerxEffect::LiquidDots,
            ZerxEffect::MagmaOrb,
            ZerxEffect::Mercury,
            ZerxEffect::SilkOrb,
            ZerxEffect::SpectrumOrb,
        ],
    ),
    (
        "粒子",
        &[
            ZerxEffect::DitherOrb,
            ZerxEffect::DotMatrix,
            ZerxEffect::DotMorph,
            ZerxEffect::DotRing,
            ZerxEffect::DotSphere,
            ZerxEffect::DotVortex,
            ZerxEffect::OrbitDots,
        ],
    ),
    ("光", &[ZerxEffect::CometRing, ZerxEffect::GlowFrame, ZerxEffect::HaloRing, ZerxEffect::SpectrumWave]),
];

#[derive(Default)]
pub struct Gallery {
    /// 打开时所有图标保持悬停状态;关闭时各自跟随鼠标。
    pub playing: bool,
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().muted_foreground;
        let row = |name: &'static str| div().flex().items_center().gap_4().child(div().w(px(72.0)).text_sm().text_color(muted).child(name));
        let still: [(&str, [Art; 3]); 4] = [
            ("line", [ZerxLine::Folder.into(), ZerxLine::FileImage.into(), ZerxLine::FileLock.into()]),
            ("solid", [ZerxSolid::Folder.into(), ZerxSolid::FileImage.into(), ZerxSolid::FileLock.into()]),
            ("duotone", [ZerxDuotone::Folder.into(), ZerxDuotone::FileImage.into(), ZerxDuotone::FileLock.into()]),
            ("color", [ZerxColor::Folder.into(), ZerxColor::FileImage.into(), ZerxColor::FileLock.into()]),
        ];
        let hover = self.playing.then_some(true);

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_4()
            .p_6()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .children(still.map(|(name, icons)| {
                row(name).children(
                    [16.0, 24.0, 48.0].map(|side| div().flex().items_center().gap_3().children(icons.map(|icon| ZerxIcon::new(icon).size(px(side))))),
                )
            }))
            .child(
                row("Icon")
                    .child(Icon::new(ZerxLine::Folder))
                    .child(Icon::new(ZerxSolid::Folder).size(px(24.0)).text_color(cx.theme().primary))
                    .child(Icon::new(ZerxDuotone::Folder).size(px(24.0)).text_color(cx.theme().danger))
                    .child(Button::new("done").icon(ZerxLine::FileCheck).label("完成"))
                    .child(ZerxLine::Folder)
                    .child(ZerxIcon::new(ZerxLine::Folder).size(px(24.0)).stroke_width(1.5).label("线宽 1.5"))
                    .child(ZerxIcon::new(ZerxLine::File).size(px(24.0)).badge(ZerxBadge::Check).badge_tone(BadgeTone::Color)),
            )
            .child(
                Button::new("play").label(if self.playing { "停止" } else { "全部播放" }).self_start().on_click(cx.listener(|this, _, _, cx| {
                    this.playing = !this.playing;
                    cx.notify();
                })),
            )
            .children(MOTIONS.map(|(style, icons)| {
                row(style)
                    .children(icons.into_iter().enumerate().map(move |(index, icon)| {
                        ZerxIcon::animated(SharedString::from(format!("{style}-{index}")), icon).size(px(40.0)).hover(hover)
                    }))
                    .child(
                        ZerxIcon::animated(SharedString::from(format!("{style}-new")), icons[0])
                            .size(px(40.0))
                            .badge(ZerxBadge::Plus)
                            .label("新建文件夹")
                            .hover(hover),
                    )
            }))
            .children(EFFECTS.map(|(group, effects)| {
                row(group)
                    .children(effects.iter().enumerate().map(|(index, &effect)| EffectIcon::new(SharedString::from(format!("{group}-{index}")), effect)))
                    // 小尺寸,跟随主题的文字颜色。
                    .child(EffectIcon::new(SharedString::from(format!("{group}-small")), effects[0]).size(px(20.0)).colors([cx.theme().foreground]).label("加载中"))
            }))
    }
}
