//! Brayer 每个收图标的组件都画得出这里的图标。
//!
//! 升级 Brayer 后 [`no_icon_slot_is_missing`] 失败,说明框架增减了收图标的地方:先在 [`every_component_draws_the_icon`] 补上,再改 [`SLOTS`]。

use std::{borrow::Cow, fs, path::Path, sync::LazyLock};

use brayer::{
    base,
    icons::{AnyIcon, IconHandle, IconSet},
    kit::{
        self, Button, Chip, Dialog, Empty, Glyphs, IconButton, Listbox, ListboxRow, Menu, MenuItem, NavGroup, NavRow, Pager, PagerKind, Palette,
        PaletteRow, PaletteSource, Segmented, Select, SelectOption, StatusSegment, Tab, Tabs, TextField, ThemePack, Tree, TreeItem,
        prefs::{self, EditableList},
    },
    theme,
    ui::{Document, NodeId},
};

use super::Page;
use crate::{ZerxBadge, ZerxColor, ZerxDuotone, ZerxIcon, ZerxLine, ZerxLineMotion, ZerxSolid};

/// 框架源码里收图标的公开接口:文件与个数。
const SLOTS: &[(&str, usize)] = &[
    ("components/badge.rs", 1),
    ("components/button.rs", 2),
    ("components/dialog.rs", 1),
    ("components/empty.rs", 1),
    ("components/field.rs", 1),
    ("components/listbox.rs", 1),
    ("components/menu.rs", 1),
    ("components/mod.rs", 1),
    ("components/nav.rs", 2),
    ("components/pager.rs", 5),
    ("components/palette.rs", 1),
    ("components/prefs.rs", 4),
    ("components/segmented.rs", 1),
    ("components/select.rs", 2),
    ("components/status.rs", 1),
    ("components/tabs.rs", 2),
    ("components/tree.rs", 2),
    ("theme.rs", 10),
];

fn drawn(page: &Page, icon: AnyIcon) -> bool {
    let doc = &page.doc;
    page.find(doc.body(), "svg").into_iter().any(|root| IconHandle { root }.current(doc) == Some(icon))
}

/// 在装好主题的新文档里运行 `mount`,确认画出了 `icons`。
#[track_caller]
fn check<const N: usize>(slot: &str, icons: [AnyIcon; N], mount: impl FnOnce(&mut Document, NodeId)) {
    check_with(slot, &theme::GEIST, icons, mount);
}

#[track_caller]
fn check_with<const N: usize>(slot: &str, pack: &ThemePack, icons: [AnyIcon; N], mount: impl FnOnce(&mut Document, NodeId)) {
    let mut page = Page::new();
    kit::install(&mut page.doc, &[pack]);
    let body = page.doc.body();
    mount(&mut page.doc, body);
    page.wait(100.0);
    for icon in icons {
        assert!(drawn(&page, icon), "{slot}: 没有画出 {}", icon.name());
    }
}

struct Commands;

impl PaletteSource for Commands {
    fn rows(&self, _: &Document, _: &str) -> Vec<PaletteRow> {
        vec![PaletteRow { icon: Some(ZerxColor::Folder.any()), ..PaletteRow::new("打开", |_, _| {}) }]
    }
}

/// 设置页的图标由关联类型给出。
#[derive(Clone, Copy, PartialEq, Eq)]
struct General;

impl prefs::Page for General {
    type Icon = ZerxDuotone;

    fn title(self) -> Cow<'static, str> {
        "通用".into()
    }

    fn icon(self) -> ZerxDuotone {
        ZerxDuotone::Folder
    }

    fn headline(self) -> Cow<'static, str> {
        "通用".into()
    }

    fn lead(self) -> Cow<'static, str> {
        "".into()
    }
}

#[test]
fn every_component_draws_the_icon() {
    let line = ZerxLine::Folder;
    let color = ZerxColor::Folder;

    check("Chip", [line.any()], |doc, body| {
        doc.mount_component::<Chip>(body, Chip::default().label("标签").icon(line));
    });
    check("Button", [color.any()], |doc, body| {
        doc.mount_component::<Button>(body, Button::default().label("打开").icon(Some(color)));
    });
    check("IconButton", [line.any()], |doc, body| {
        doc.mount_component::<IconButton>(body, IconButton::default().label("打开").icon(line));
    });
    check("Dialog", [line.any()], |doc, body| {
        Dialog::new("标题").icon(line).open(doc, body);
    });
    check("Empty", [ZerxDuotone::Folder.any()], |doc, body| {
        doc.mount_component::<Empty>(body, Empty::default().icon(ZerxDuotone::Folder).title("没有文件"));
    });
    check("TextField", [line.any()], |doc, body| {
        doc.mount_component::<TextField>(body, TextField::<()>::default().label("名称").icon(line));
    });
    check("Listbox", [color.any()], |doc, body| {
        let row = ListboxRow { icon: Some(color.any()), label: "文件夹".into(), ..ListboxRow::default() };
        doc.mount_component::<Listbox>(body, Listbox::new(vec![row]));
    });
    check("MenuItem", [ZerxSolid::Folder.any()], |doc, _| {
        Menu::default().label("文件").items([MenuItem::new("打开").lead(ZerxSolid::Folder)]).open(doc, 10.0, 10.0);
    });
    check("decorative_icon", [color.any()], |doc, body| {
        kit::decorative_icon(doc, color, body);
    });
    check("prefs::Page", [ZerxDuotone::Folder.any()], |doc, body| {
        kit::decorative_icon(doc, prefs::Page::icon(General), body);
    });
    check("NavGroup", [line.any(), color.any()], |doc, body| {
        let group = NavGroup::default().key("files").label("文件").action((line, "新建", "新建")).mount(doc, body);
        doc.mount_component::<NavRow>(group.items, NavRow::default().id("all").label("全部").icon(color));
    });
    check("Pager", [ZerxLine::File.any(), ZerxLine::FileCheck.any()], |doc, body| {
        let pager = Pager::<()>::default().kind(PagerKind::Pages).pages((0..9).collect(), 4);
        doc.mount_component::<Pager>(body, pager.icons(line, ZerxLine::File, ZerxLine::FileCheck, color));
    });
    check("Palette", [color.any()], |doc, body| {
        let root = doc.mount_component::<Palette>(body, Palette::new(Commands).label("命令"));
        let palette = doc.component_state::<Palette>(root).unwrap().handle();
        palette.open(doc);
    });
    check("EditableList", [line.any(), ZerxLine::File.any()], |doc, body| {
        let list = EditableList::mount(doc, body, 1, "");
        let row = list.row(doc, "");
        EditableList::action(doc, row, line, "移除", "移除", |_| {});
        EditableList::add(doc, body, ZerxLine::File, "添加", |_| {});
    });
    check("Segmented", [line.any()], |doc, body| {
        doc.mount_component::<Segmented>(body, Segmented::default().icon_option("files", line, "文件").value("files"));
    });
    check("Select", [color.any()], |doc, body| {
        let options = vec![SelectOption::new("a".to_owned(), "文件夹").icon(color)];
        let root = doc.mount_component::<Select>(body, Select::default().label("位置").options(options).value("a".to_owned()));
        Select::open_menu(doc, root);
    });
    check("StatusSegment", [line.any()], |doc, body| {
        doc.mount_component::<StatusSegment>(body, StatusSegment::action().icon(line).text("main"));
    });
    check("Tabs", [color.any()], |doc, body| {
        doc.mount_component::<Tabs>(body, Tabs::<()>::default().label("文件").selected("a").tabs(vec![Tab::new("a", "文件夹").icon(color)]));
    });
    check("Tree", [color.any()], |doc, body| {
        doc.mount_component::<Tree>(body, Tree::default().label("文件").items(vec![TreeItem::new("src", "src").icon(color)]));
    });
}

/// 主题的 `Glyphs` 决定组件自带的图形:下拉箭头、勾、关闭等。
#[test]
fn a_theme_can_replace_the_glyphs() {
    static GLYPHS: LazyLock<Glyphs> = LazyLock::new(|| Glyphs { chev: ZerxLine::File.any(), ..Glyphs::DEFAULT });
    let pack = ThemePack { glyphs: &GLYPHS, ..theme::GEIST };
    check_with("NavGroup", &pack, [ZerxLine::File.any()], |doc, body| {
        NavGroup::default().key("files").label("文件").mount(doc, body);
    });
}

/// `base` 的组件不收图标,内容由应用放进去。
#[test]
fn base_components_hold_icons_as_children() {
    let mut page = Page::new();
    let body = page.doc.body();
    let toggle = page.doc.mount_component::<base::Toggle>(body, base::Toggle::default());
    let icon = page.icon(toggle, ZerxIcon::new(ZerxLineMotion::Folder).badge(ZerxBadge::Plus));
    page.doc.patch_component::<base::Toggle>(toggle, base::Toggle::default().pressed(true));
    page.wait(100.0);
    assert_eq!(page.doc.parent(icon), Some(toggle));
}

/// 一行源码是不是收图标的公开接口。
fn is_slot(line: &str) -> bool {
    let line = line.trim_start();
    !line.starts_with("//") && (line.contains("impl IconSet") || line.starts_with("type Icon: IconSet") || (line.starts_with("pub ") && line.contains("AnyIcon")))
}

fn count(root: &Path, directory: &Path, found: &mut Vec<(String, usize)>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            count(root, &path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let slots = fs::read_to_string(&path).unwrap().lines().filter(|line| is_slot(line)).count();
            if slots > 0 {
                found.push((path.strip_prefix(root).unwrap().to_str().unwrap().replace('\\', "/"), slots));
            }
        }
    }
}

/// `Cargo.lock` 锁定的那份源码,在 cargo 的 git 缓存里。
fn slots(repository: &str, source: &str) -> Vec<(String, usize)> {
    let lock = include_str!("../../Cargo.lock");
    let start = lock.find(&format!("github.com/zerx-lab/{repository}?")).unwrap();
    let commit = &lock[start..].split_once('#').unwrap().1[..7];
    let home = std::env::var_os("CARGO_HOME").map_or_else(|| std::env::home_dir().unwrap().join(".cargo"), Into::into);
    let root = fs::read_dir(home.join("git/checkouts"))
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_name().to_str().is_some_and(|name| name.starts_with(&format!("{repository}-"))))
        .map(|entry| entry.path().join(commit).join(source))
        .find(|path| path.is_dir())
        .unwrap_or_else(|| panic!("cargo 的缓存里没有 {repository} {commit}"));
    let mut found = Vec::new();
    count(&root, &root, &mut found);
    found.sort();
    found
}

#[test]
fn no_icon_slot_is_missing() {
    let expected: Vec<_> = SLOTS.iter().map(|&(file, count)| (file.to_owned(), count)).collect();
    assert_eq!(slots("tern", "lib/kit/src"), expected);
    assert_eq!(slots("brayer", "crates/base/src"), []);
}
