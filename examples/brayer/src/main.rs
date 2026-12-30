//! `cargo run` 打开窗口;`cargo run -- shot gallery` 不开窗口,把深浅两色截图写到 `target/shots`。

use brayer::{
    icons::IconSet,
    kit::{self, Button, Chip, IconButton, MenuItem, NavRow, Segmented, Tab, Tabs, TextField, Theme, Tree, TreeItem},
    prelude::*,
    sheet, theme,
    ui::Tag,
};
use zerx_icons_brayer::{
    BadgeTone, Effect, EffectIcon, MotionIcon, ZerxBadge, ZerxColor, ZerxColorMotion, ZerxDuotone, ZerxDuotoneMotion, ZerxEffect, ZerxIcon,
    ZerxLine, ZerxLineMotion, ZerxSolid, ZerxSolidMotion,
};

/// 每种风格各一个 hold、spin、nudge、draw。
const MOTIONS: [(&str, [MotionIcon; 4]); 4] = [
    ("line", [ZerxLineMotion::Folder, ZerxLineMotion::FileDisc, ZerxLineMotion::FileApk, ZerxLineMotion::FileCheck]),
    ("solid", [ZerxSolidMotion::Folder, ZerxSolidMotion::FileDisc, ZerxSolidMotion::FileApk, ZerxSolidMotion::FileCheck]),
    ("duotone", [ZerxDuotoneMotion::Folder, ZerxDuotoneMotion::FileDisc, ZerxDuotoneMotion::FileApk, ZerxDuotoneMotion::FileCheck]),
    ("color", [ZerxColorMotion::Folder, ZerxColorMotion::FileDisc, ZerxColorMotion::FileApk, ZerxColorMotion::FileCheck]),
];

const EFFECTS: [(&str, &[Effect]); 3] = [
    ("材质", &[ZerxEffect::Bubble, ZerxEffect::GlassOrb, ZerxEffect::LiquidDots, ZerxEffect::MagmaOrb, ZerxEffect::Mercury, ZerxEffect::SpectrumOrb]),
    ("粒子", &[ZerxEffect::DitherOrb, ZerxEffect::DotMatrix, ZerxEffect::DotRing, ZerxEffect::DotSphere, ZerxEffect::DotVortex, ZerxEffect::OrbitDots]),
    ("光", &[ZerxEffect::CometRing, ZerxEffect::GlowFrame, ZerxEffect::HaloRing, ZerxEffect::SpectrumWave]),
];

struct Gallery {
    doc: Document,
}

impl Doc for Gallery {
    fn ui(&mut self) -> &mut Document {
        &mut self.doc
    }

    fn preferences(&mut self, system: Preferences) -> Preferences {
        Theme::follow(&mut self.doc, system)
    }
}

fn window() -> WindowOptions {
    WindowOptions { title: "Zerx Icons".into(), size: Size::new(760.0, 900.0), ..WindowOptions::default() }
}

fn row(doc: &mut Document, page: NodeId, name: &str) -> NodeId {
    let row = doc.create(Tag::Div);
    doc.add_class(row, "row");
    doc.append(page, row);
    let label = doc.create(Tag::Span);
    doc.append(row, label);
    doc.set_text(label, name);
    row
}

fn stills(doc: &mut Document, page: NodeId, name: &str, icons: [impl IconSet + Into<MotionIcon>; 3]) {
    let row = row(doc, page, name);
    for size in [16.0, 24.0, 48.0] {
        for icon in icons {
            doc.mount_component::<ZerxIcon>(row, ZerxIcon::new(icon).size(size));
        }
    }
}

fn components(doc: &mut Document, page: NodeId) {
    let first = row(doc, page, "按钮");
    doc.mount_component::<Button>(first, Button::default().label("打开").icon(Some(ZerxLine::Folder)));
    doc.mount_component::<Button>(first, Button::default().label("完成").accent(true).icon(Some(ZerxLine::FileCheck)));
    doc.mount_component::<IconButton>(first, IconButton::default().label("文件").icon(ZerxSolid::File));
    doc.mount_component::<Chip>(first, Chip::default().label("图片").icon(ZerxDuotone::FileImage));
    let styles = Segmented::default().class("mode-seg").icon_option("line", ZerxLine::Folder, "线条").icon_option("solid", ZerxSolid::Folder, "实心").value("line");
    doc.mount_component::<Segmented>(first, styles);

    let second = row(doc, page, "容器");
    let tabs = vec![Tab::new("a", "文件夹").icon(ZerxColor::Folder), Tab::new("b", "图片").icon(ZerxColor::FileImage)];
    doc.mount_component::<Tabs>(second, Tabs::<()>::default().label("位置").selected("a").tabs(tabs));
    doc.mount_component::<NavRow>(second, NavRow::default().id("files").label("全部文件").icon(ZerxColor::File));
    doc.mount_component::<TextField>(second, TextField::<()>::default().label("名称").placeholder("名称").icon(ZerxLine::File));
    let menu = doc.mount_component::<Button>(second, Button::default().label("菜单"));
    doc.set_attr(menu, "id", "menu");
    doc.on(menu, EventKind::Click, move |doc, _| {
        let items = [MenuItem::new("打开").lead(ZerxLine::Folder), MenuItem::new("锁定").lead(ZerxColor::FileLock)];
        kit::Menu::default().label("文件").items(items).open_below(doc, menu);
    });

    let third = row(doc, page, "树");
    // 只收静态图标的组件也能带徽标。
    let locked = ZerxIcon::new(ZerxColor::Folder).badge(ZerxBadge::Lock).any();
    let items = vec![TreeItem::new("src", "src").icon(ZerxColor::Folder), TreeItem::new("keys", "keys").icon(locked)];
    doc.mount_component::<Tree>(third, Tree::default().label("文件").items(items));
}

fn motions(doc: &mut Document, page: NodeId) {
    let toggle = row(doc, page, "动画");
    let button = doc.mount_component::<Button>(toggle, Button::default().label("全部播放"));
    doc.set_attr(button, "id", "play");
    let mut icons = Vec::new();
    for (style, list) in MOTIONS {
        let row = row(doc, page, style);
        let plain = list.map(|icon| ZerxIcon::new(icon).size(40.0));
        let badged = ZerxIcon::new(list[0]).size(40.0).badge(ZerxBadge::Plus).label("新建文件夹");
        for icon in plain.into_iter().chain([badged]) {
            icons.push((doc.mount_component::<ZerxIcon>(row, icon.clone()), icon));
        }
    }
    let playing = std::cell::Cell::new(false);
    doc.on(button, EventKind::Click, move |doc, _| {
        playing.set(!playing.get());
        for (node, icon) in &icons {
            // 停止后各自跟随指针。
            doc.patch_component::<ZerxIcon>(*node, icon.clone().play(playing.get().then_some(true)));
        }
        doc.patch_component::<Button>(button, Button::default().label(if playing.get() { "停止" } else { "全部播放" }));
    });
}

fn effects(doc: &mut Document, page: NodeId) {
    for (group, effects) in EFFECTS {
        let row = row(doc, page, group);
        for &effect in effects {
            doc.mount_component::<EffectIcon>(row, EffectIcon::new(effect));
        }
        // 小尺寸,跟随文字颜色。
        doc.mount_component::<EffectIcon>(row, EffectIcon::new(effects[0]).size(20.0).text_color().label("加载中"));
    }
}

#[brayer::app(
    name = "zerx-icons",
    id = "dev.zerx.icons.brayer",
    window = window,
    extensions = [kit::chrome::Chrome],
    goldens = "goldens",
    harness,
    crate = brayer::window,
    harness_crate = brayer::harness
)]
fn boot(_args: &[String], _mode: Mode) -> Result<Gallery, String> {
    let mut doc = <Gallery as App>::new_ui();
    kit::install(&mut doc, &[&theme::GEIST]);
    doc.add_style(sheet!("gallery.css"));
    let page = doc.create(Tag::Main);
    doc.append(doc.body(), page);

    stills(&mut doc, page, "line", [ZerxLine::Folder, ZerxLine::FileImage, ZerxLine::FileLock]);
    stills(&mut doc, page, "solid", [ZerxSolid::Folder, ZerxSolid::FileImage, ZerxSolid::FileLock]);
    stills(&mut doc, page, "duotone", [ZerxDuotone::Folder, ZerxDuotone::FileImage, ZerxDuotone::FileLock]);
    stills(&mut doc, page, "color", [ZerxColor::Folder, ZerxColor::FileImage, ZerxColor::FileLock]);
    let badges = row(&mut doc, page, "徽标");
    for icon in [
        ZerxIcon::new(ZerxLine::File).badge(ZerxBadge::Check).badge_tone(BadgeTone::Color),
        ZerxIcon::new(ZerxSolid::File).badge(ZerxBadge::Lock),
        ZerxIcon::new(ZerxDuotone::File).badge(ZerxBadge::Alert),
        ZerxIcon::new(ZerxColor::File).badge(ZerxBadge::Plus),
    ] {
        doc.mount_component::<ZerxIcon>(badges, icon.size(24.0));
    }
    components(&mut doc, page);
    motions(&mut doc, page);
    effects(&mut doc, page);
    Ok(Gallery { doc })
}
