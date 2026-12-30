mod all;
mod kit;

use brayer::{
    icons::{AnyIcon, IconSet, IconStyle, check_svg},
    ui::{Document, InputEvent, Modifiers, NodeId, Pointer, Tag, css::Property, ui},
};

use crate::{BadgeTone, ZerxBadge, ZerxColor, ZerxDuotone, ZerxIcon, ZerxLine, ZerxLineMotion, ZerxSolid, ZerxSolidMotion};

/// 没有窗口的文档,时间由测试推进。
struct Page {
    doc: Document,
    now: f64,
}

impl Page {
    fn new() -> Self {
        let mut doc = Document::new();
        doc.set_viewport(400.0, 400.0, 1.0);
        assert!(doc.add_sheet("test.css", "button { width: 100px; height: 40px }").is_empty());
        Self { doc, now: 0.0 }
    }

    /// 过去 `ms` 毫秒,像窗口那样一帧帧推进。
    fn wait(&mut self, ms: f64) {
        let end = self.now + ms;
        while self.now < end {
            self.now = (self.now + 16.0).min(end);
            self.doc.begin_layout_batch();
            self.doc.update(self.now);
            self.doc.run_callbacks();
            self.doc.finish_layout(|_| {});
            self.doc.dispatch_pending();
        }
    }

    fn point(&mut self, x: f32, y: f32) {
        self.doc.handle_input(InputEvent::PointerMove { x, y, pointer: Pointer::MOUSE, mods: Modifiers::default() });
    }

    fn button(&mut self) -> NodeId {
        let button = self.doc.create(Tag::Button);
        self.doc.append(self.doc.body(), button);
        button
    }

    fn icon(&mut self, parent: NodeId, icon: ZerxIcon) -> NodeId {
        self.doc.mount_component::<ZerxIcon>(parent, icon)
    }

    fn find(&self, root: NodeId, selector: &str) -> Vec<NodeId> {
        self.doc.query_all_in(root, selector).unwrap()
    }

    fn style(&self, node: NodeId, property: Property) -> String {
        format!("{:?}", self.doc.node(node).style().computed.get(property))
    }

    fn attr(&self, node: NodeId, name: &str) -> Option<String> {
        self.doc.attr(node, name)?.text().map(|text| text.into_owned())
    }
}

#[test]
fn every_icon_is_one_the_framework_would_generate() {
    for icon in all::ALL {
        let still = icon.still;
        check_svg(still.source).unwrap_or_else(|error| panic!("{}: {error}", still.name));
        // 框架自己读一遍同一份 SVG,尺寸与上色方式必须和生成的一致。
        let read = AnyIcon::leak(still.name.into(), still.source.into()).unwrap();
        assert_eq!((read.size(), read.style()), (still.size, still.style), "{}", still.name);
    }
}

#[test]
fn every_animated_icon_mounts() {
    let mut page = Page::new();
    let body = page.doc.body();
    for &icon in all::ALL {
        let root = page.icon(body, ZerxIcon::new(icon).badge(ZerxBadge::Check));
        assert_eq!(icon.moving.is_some(), !page.find(root, "[data-zx]").is_empty(), "{}", icon.still.name);
        page.doc.remove(root);
    }
}

#[test]
fn icons_compare_by_identity() {
    assert_eq!(ZerxLine::Folder, ZerxLine::Folder);
    assert_eq!(ZerxLine::Folder.any(), ZerxLine::Folder.any());
    assert_ne!(ZerxLine::Folder, ZerxLine::File);
    assert_eq!(format!("{:?}", ZerxLine::Folder), "ZerxLine(folder)");
}

#[test]
fn a_style_imported_as_icon_works_in_markup() {
    use ZerxDuotone as Icon;
    let mut page = Page::new();
    let body = page.doc.body();
    let root = ui!(retain &mut page.doc, body => <div><i:folder/></div>);
    let icon = page.doc.children(root)[0];
    assert_eq!(brayer::icons::IconHandle { root: icon }.current(&page.doc), Some(ZerxDuotone::Folder.any()));
}

#[test]
fn hovering_the_button_plays_and_leaving_returns() {
    let mut page = Page::new();
    let button = page.button();
    let icon = page.icon(button, ZerxIcon::new(ZerxLineMotion::Folder));
    page.wait(100.0);
    let part = page.find(icon, "[data-zx=hold]")[0];
    let rest = page.style(part, Property::Transform);

    // 按钮里图标以外的地方。
    page.point(90.0, 35.0);
    page.wait(1000.0);
    let held = page.style(part, Property::Transform);
    assert_ne!(rest, held);
    page.point(390.0, 390.0);
    page.wait(1000.0);
    assert_eq!(page.style(part, Property::Transform), rest);
}

#[test]
fn play_overrides_the_pointer_and_reduced_motion_overrides_both() {
    let mut page = Page::new();
    let button = page.button();
    let icon = page.icon(button, ZerxIcon::new(ZerxLineMotion::Folder).play(false));
    page.wait(100.0);
    let part = page.find(icon, "[data-zx=hold]")[0];
    let rest = page.style(part, Property::Transform);
    page.point(90.0, 35.0);
    page.wait(1000.0);
    assert_eq!(page.style(part, Property::Transform), rest);

    page.doc.patch_component::<ZerxIcon>(icon, ZerxIcon::new(ZerxLineMotion::Folder).play(true));
    page.wait(1000.0);
    assert_ne!(page.style(part, Property::Transform), rest);
    page.doc.set_reduced_motion(true);
    page.wait(1000.0);
    assert_eq!(page.style(part, Property::Transform), rest);
}

#[test]
fn overlapping_solid_parts_only_show_while_playing() {
    let icon = all::ALL.iter().find(|icon| icon.moving.is_some_and(|svg| svg.contains("data-zx-layer='rest-hold'"))).unwrap();
    let mut page = Page::new();
    let body = page.doc.body();
    let root = page.icon(body, ZerxIcon::new(*icon).play(false));
    page.wait(100.0);
    let [rest, parts] = ["rest-hold", "parts-hold"].map(|layer| page.find(root, &format!("[data-zx-layer={layer}]"))[0]);
    let shown = |page: &Page| [rest, parts].map(|node| page.style(node, Property::Visibility));
    let still = shown(&page);
    assert_ne!(still[0], still[1]);
    page.doc.patch_component::<ZerxIcon>(root, ZerxIcon::new(*icon).play(true));
    page.wait(1000.0);
    let playing = shown(&page);
    assert_eq!([&playing[0], &playing[1]], [&still[1], &still[0]]);
}

#[test]
fn copies_of_one_icon_do_not_share_ids() {
    let mut page = Page::new();
    let body = page.doc.body();
    let roots = [(); 2].map(|()| page.icon(body, ZerxIcon::new(ZerxColor::Folder).badge(ZerxBadge::Plus)));
    let ids = roots.map(|root| page.find(root, "[id]").iter().map(|&node| page.attr(node, "id").unwrap()).collect::<Vec<_>>());
    assert!(ids[0].len() > 1);
    assert!(ids[0].iter().all(|id| !ids[1].contains(id)));
}

#[test]
fn a_patch_keeps_the_elements_unless_the_picture_changed() {
    let mut page = Page::new();
    let body = page.doc.body();
    let icon = ZerxIcon::new(ZerxSolidMotion::Folder);
    let root = page.icon(body, icon.clone());
    let before = page.doc.children(root).to_vec();
    page.doc.patch_component::<ZerxIcon>(root, icon.clone().size(24.0).label("文件夹"));
    assert_eq!(page.doc.children(root), before);
    assert_eq!(page.attr(root, "aria-label").as_deref(), Some("文件夹"));
    assert_eq!((page.attr(root, "role").as_deref(), page.attr(root, "aria-hidden")), (Some("img"), None));
    page.doc.patch_component::<ZerxIcon>(root, icon.badge(ZerxBadge::Lock));
    assert_ne!(page.doc.children(root), before);
    assert_eq!((page.attr(root, "role"), page.attr(root, "aria-hidden").as_deref()), (None, Some("true")));
}

#[test]
fn badged_icons_go_to_components_that_take_icons() {
    let plain = ZerxIcon::new(ZerxLine::Folder);
    assert_eq!(plain.any(), ZerxLine::Folder.any());

    let badged = plain.clone().badge(ZerxBadge::Lock);
    assert_eq!(badged.any(), badged.any());
    assert_eq!(badged.any().style(), IconStyle::Stroke);
    assert_ne!(badged.any(), badged.clone().badge_tone(BadgeTone::Color).any());
    assert_eq!(ZerxIcon::new(ZerxSolid::Folder).badge(ZerxBadge::Lock).any().style(), IconStyle::Fill);
    for icon in all::ALL {
        for tone in [BadgeTone::Mono, BadgeTone::Color] {
            let icon = ZerxIcon::new(*icon).badge(ZerxBadge::Alert).badge_tone(tone).any();
            check_svg(icon.source()).unwrap_or_else(|error| panic!("{}: {error}", icon.name()));
        }
    }
}
