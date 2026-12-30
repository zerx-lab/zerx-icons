//! `DataTable` 的行为测试:排序、选择键、移动行、就地编辑、搜索和保存的视图。

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::{
    self as gpui, AnyElement, App, AppContext as _, Context, Entity, IntoElement as _, Modifiers,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};
use zerx_ui_gpui::*;

#[derive(Clone)]
struct Person {
    id: &'static str,
    name: &'static str,
    age: i64,
}

fn people() -> Vec<Person> {
    vec![
        Person { id: "a", name: "Ada", age: 36 },
        Person { id: "g", name: "Grace", age: 45 },
        Person { id: "n", name: "Alan", age: 41 },
    ]
}

struct Host(Box<dyn Fn(&mut Window, &mut App) -> AnyElement>);

impl Render for Host {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl gpui::IntoElement {
        div().size_full().flex().flex_col().p(px(20.)).child((self.0)(window, cx))
    }
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    for _ in 0..4 {
        cx.executor().advance_clock(Duration::from_millis(100));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

fn table(cx: &mut TestAppContext) -> Entity<DataTableState> {
    cx.update(zerx_ui_gpui::init);
    cx.new(|_| {
        DataTableState::new(
            people(),
            vec![
                row_handle_column(),
                select_column(),
                DataTableColumn::new("name")
                    .header("Name")
                    .value(|p: &Person| p.name)
                    .editable(true),
                DataTableColumn::new("age")
                    .header("Age")
                    .value(|p: &Person| p.age)
                    .kind(ColumnType::Number),
            ],
        )
        .row_id(|p: &Person| p.id)
    })
}

fn open(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
) -> &mut VisualTestContext {
    let (_, cx) = cx.add_window_view(|_, _| Host(Box::new(build)));
    settle(cx);
    cx
}

fn top(cx: &mut VisualTestContext, selector: &'static str) -> gpui::Pixels {
    cx.debug_bounds(selector).expect(selector).top()
}

fn click(cx: &mut VisualTestContext, selector: &'static str, modifiers: Modifiers) {
    let at = cx.debug_bounds(selector).expect(selector).center();
    cx.simulate_mouse_move(at, None, modifiers);
    cx.simulate_click(at, modifiers);
    settle(cx);
}

fn keys(cx: &mut VisualTestContext, keystrokes: &str) {
    cx.simulate_keystrokes(keystrokes);
    settle(cx);
}

fn selection(table: &Entity<DataTableState>, cx: &mut VisualTestContext) -> Vec<String> {
    let mut ids = cx.read(|cx| table.read(cx).selection().to_vec());
    ids.sort();
    ids
}

#[gpui_kit::test]
fn arrow_down_goes_from_the_search_into_the_first_row(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(DataTableSearch::new("s", &shown).collapsible(false))
            .child(DataTable::new("t", &shown))
            .into_any_element()
    });
    click(cx, "zx-dt-search", Modifiers::none());
    keys(cx, "a");
    keys(cx, "down space");
    // 焦点在第一行上:Space 选中它。
    assert_eq!(selection(&state, cx), ["a"]);
}

#[gpui_kit::test]
fn the_wheel_scrolls_a_table_wider_than_its_container(cx: &mut TestAppContext) {
    cx.update(zerx_ui_gpui::init);
    let state = cx.new(|_| {
        let columns = ["one", "two", "three"]
            .map(|id| DataTableColumn::new(id).width(120.).value(|r: &&str| *r));
        DataTableState::new(vec!["a"], columns.into()).row_id(|r: &&str| *r)
    });
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div().w(px(200.)).child(DataTable::new("t", &shown)).into_any_element()
    });
    let left = |cx: &mut VisualTestContext| cx.debug_bounds("zx-dt-cell-a-two").expect("two").left();
    let before = left(cx);
    let at = cx.debug_bounds("zx-dt-cell-a-two").expect("two").center();
    cx.simulate_event(gpui::ScrollEvent {
        position: at,
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(-60.), px(0.))),
        ..Default::default()
    });
    settle(cx);
    assert_eq!(before - left(cx), px(60.));
}

/// 表头按读序先画、表身后画,滚到吸顶表头下面的行不能抢走表头的点击。
#[gpui_kit::test]
fn rows_scrolled_under_a_sticky_header_do_not_take_its_clicks(cx: &mut TestAppContext) {
    cx.update(zerx_ui_gpui::init);
    let state = cx.new(|_| {
        DataTableState::new(
            (0..10).collect::<Vec<i64>>(),
            vec![
                select_column(),
                DataTableColumn::new("n").header("N").value(|n: &i64| *n),
            ],
        )
        .row_id(|n: &i64| n.to_string())
    });
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .h(px(150.))
            .flex()
            .flex_col()
            .child(DataTable::new("t", &shown).fill(true))
            .into_any_element()
    });
    let first = cx.debug_bounds("zx-dt-cell-0-n").expect("first row");
    let head = gpui::point(first.center().x, first.top() - px(18.));
    cx.simulate_event(gpui::ScrollEvent {
        position: first.center(),
        delta: gpui::ScrollDelta::Pixels(gpui::point(px(0.), px(-60.))),
        ..Default::default()
    });
    settle(cx);
    assert!(cx.debug_bounds("zx-dt-cell-0-n").expect("first row").top() < first.top());
    cx.simulate_click(head, Modifiers::shift());
    settle(cx);
    let sort = cx.read(|cx| state.read(cx).sort().to_vec());
    assert_eq!(sort, [DataTableSort { id: "n".into(), desc: false }]);
    assert!(selection(&state, cx).is_empty());
}

#[gpui_kit::test]
fn switching_editing_on_remeasures_the_date_column(cx: &mut TestAppContext) {
    cx.update(zerx_ui_gpui::init);
    let state = cx.new(|_| {
        DataTableState::new(
            vec![("a", "2027-01-15", "x"), ("g", "2027-01-22", "a long trailing value")],
            vec![
                DataTableColumn::new("due")
                    .value(|r: &(&str, &str, &str)| r.1)
                    .kind(ColumnType::Date)
                    .editable(true),
                DataTableColumn::new("tail").value(|r: &(&str, &str, &str)| r.2),
            ],
        )
        .row_id(|r: &(&str, &str, &str)| r.0)
        // 固定列不参与压缩,这里不要。
        .pinning(false)
    });
    let editing = Rc::new(std::cell::Cell::new(false));
    let (shown, edit) = (state.clone(), editing.clone());
    let cx = open(cx, move |_, _| {
        let mut grid = DataTable::new("t", &shown);
        if edit.get() {
            grid = grid.on_cell_edit(|_, _, _| {});
        }
        div().w(px(150.)).child(grid).into_any_element()
    });
    let tail = |cx: &mut VisualTestContext| cx.debug_bounds("zx-dt-cell-a-tail").expect("tail");
    let right = cx.debug_bounds("zx-data-table").expect("table").right();
    let resting = tail(cx).left();
    for (on, grown) in [(true, true), (false, false)] {
        editing.set(on);
        cx.update(|window, _| window.refresh());
        settle(cx);
        // 控件里带星期,比只读的写法长。
        assert_eq!(tail(cx).left() > resting, grown, "editing={on}");
    }
    // 编辑时表格撑出了容器,关掉后按容器的宽重新分配。
    assert!(tail(cx).right() <= right, "{:?} > {right:?}", tail(cx).right());
}

#[gpui_kit::test]
fn shift_clicking_a_header_sorts_without_opening_its_menu(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| DataTable::new("t", &shown).into_any_element());
    let ada = top(cx, "zx-dt-cell-a-name");
    let head = cx.debug_bounds("zx-dt-cell-a-age").expect("age cell");
    let at = gpui::point(head.center().x, head.top() - px(18.));
    cx.simulate_click(at, Modifiers::shift());
    settle(cx);
    cx.simulate_click(at, Modifiers::shift());
    settle(cx);
    let sort = cx.read(|cx| state.read(cx).sort().to_vec());
    assert_eq!(sort, [DataTableSort { id: "age".into(), desc: true }]);
    // 降序:45 在最上面。
    assert_eq!(top(cx, "zx-dt-cell-g-name"), ada);
}

#[gpui_kit::test]
fn shift_enter_on_a_header_sorts_without_opening_its_menu(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| DataTable::new("t", &shown).into_any_element());
    let head = cx.debug_bounds("zx-dt-cell-a-age").expect("age cell");
    let at = gpui::point(head.center().x, head.top() - px(18.));
    // 点开菜单再关掉,焦点回到表头。
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    keys(cx, "escape");
    keys(cx, "shift-enter");
    keys(cx, "shift-enter");
    let sort = cx.read(|cx| state.read(cx).sort().to_vec());
    assert_eq!(sort, [DataTableSort { id: "age".into(), desc: true }]);
}

#[gpui_kit::test]
fn tab_reaches_the_column_headers(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .child(DataTableSearch::new("s", &shown).collapsible(false))
            .child(DataTable::new("t", &shown))
            .into_any_element()
    });
    click(cx, "zx-dt-search", Modifiers::none());
    // Tab 键由应用根绑定,这里直接走它调用的方法。停到标题上时 Shift+回车给它排序。
    for _ in 0..4 {
        cx.update(|window, cx| window.focus_next(cx));
        settle(cx);
        keys(cx, "shift-enter");
    }
    let sort = cx.read(|cx| state.read(cx).sort().to_vec());
    let ids: Vec<_> = sort.iter().map(|sort| sort.id.as_str()).collect();
    assert_eq!(ids, ["name", "age"]);
}

#[gpui_kit::test]
fn the_header_checkbox_takes_clicks_and_space(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| DataTable::new("t", &shown).into_any_element());
    let cell = cx.debug_bounds("zx-dt-cell-a-__select").expect("select cell");
    let at = gpui::point(cell.center().x, cell.top() - px(18.));
    cx.simulate_mouse_move(at, None, Modifiers::none());
    cx.simulate_click(at, Modifiers::none());
    settle(cx);
    assert_eq!(selection(&state, cx), ["a", "g", "n"]);
    // Space 的点击在松开时触发,要成对发送。
    let keystroke = gpui::Keystroke::parse("space").unwrap();
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
    settle(cx);
    assert!(selection(&state, cx).is_empty());
}

#[gpui_kit::test]
fn dragging_a_row_keeps_other_tooltips_closed_and_escape_drops_it(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let moves = Rc::new(RefCell::new(0));
    let seen = moves.clone();
    let cx = open(cx, move |_, _| {
        let seen = seen.clone();
        DataTable::new("t", &shown)
            .on_row_reorder(move |_, _, _| *seen.borrow_mut() += 1)
            .into_any_element()
    });
    let from = cx.debug_bounds("zx-dt-cell-a-__handle").expect("handle").center();
    let to = cx.debug_bounds("zx-dt-cell-g-__handle").expect("handle").center();
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, gpui::MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
    settle(cx);
    cx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
    cx.executor().advance_clock(Duration::from_secs(2));
    settle(cx);
    assert!(cx.debug_bounds("zx-tooltip-bubble").is_none());
    keys(cx, "escape");
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    settle(cx);
    assert!(cx.debug_bounds("zx-dt-drag-mask").is_none());
    assert_eq!(*moves.borrow(), 0);
}

#[gpui_kit::test]
fn rows_are_selected_and_cleared_from_the_keyboard(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| DataTable::new("t", &shown).into_any_element());
    keys(cx, "tab tab tab");
    click(cx, "zx-dt-cell-a-__select", Modifiers::none());
    assert_eq!(selection(&state, cx), ["a"]);
    keys(cx, "down shift-down");
    assert_eq!(selection(&state, cx), ["a", "g", "n"]);
    keys(cx, "escape");
    assert!(selection(&state, cx).is_empty());
    keys(cx, "x");
    assert_eq!(selection(&state, cx), ["n"]);
    keys(cx, "cmd-a");
    assert_eq!(selection(&state, cx), ["a", "g", "n"]);
}

#[gpui_kit::test]
fn alt_arrows_move_the_focused_row_and_sorting_asks_first(cx: &mut TestAppContext) {
    let state = table(cx);
    let moves: Rc<RefCell<Vec<(Vec<String>, String, Place)>>> = Rc::default();
    let (shown, seen) = (state.clone(), moves.clone());
    let cx = open(cx, move |_, _| {
        let seen = seen.clone();
        DataTable::new("t", &shown)
            .on_row_reorder(move |step, _, _| {
                seen.borrow_mut().push((
                    step.row_ids.clone(),
                    step.target_id.clone(),
                    step.place,
                ))
            })
            .into_any_element()
    });
    click(cx, "zx-dt-cell-a-__select", Modifiers::none());
    keys(cx, "escape alt-down");
    assert_eq!(
        *moves.borrow(),
        [(vec!["a".to_owned()], "g".to_owned(), Place::After)]
    );
    cx.update(|_, cx| {
        state.update(cx, |table, cx| {
            table.set_sorting(vec![DataTableSort { id: "age".into(), desc: false }], cx)
        })
    });
    settle(cx);
    keys(cx, "alt-down");
    // 排序中先确认,不直接移动。
    assert_eq!(moves.borrow().len(), 1);
}

#[gpui_kit::test]
fn typing_in_a_cell_reports_the_edit_and_keeps_the_row_in_place(cx: &mut TestAppContext) {
    let state = table(cx);
    cx.update(|cx| {
        state.update(cx, |table, cx| {
            table.set_sorting(vec![DataTableSort { id: "name".into(), desc: false }], cx)
        })
    });
    let rows = Rc::new(RefCell::new(people()));
    let (shown, edits) = (state.clone(), rows.clone());
    let cx = open(cx, move |_, _| {
        let (table, rows) = (shown.clone(), edits.clone());
        DataTable::new("t", &shown)
            .on_cell_edit(move |edit, _, cx| {
                let next = {
                    let mut rows = rows.borrow_mut();
                    let row = rows.iter_mut().find(|row| row.id == edit.row_id).unwrap();
                    let Value::Text(name) = &edit.value else { return };
                    row.name = name.clone().leak();
                    rows.clone()
                };
                table.update(cx, |table, cx| table.set_data(next, cx));
            })
            .into_any_element()
    });
    let before = top(cx, "zx-dt-cell-a-name");
    click(cx, "zx-dt-cell-a-name", Modifiers::none());
    cx.simulate_keystrokes("secondary-a");
    cx.simulate_input("Zed");
    settle(cx);
    assert_eq!(rows.borrow()[0].name, "Zed");
    // 按名字排序,改完仍停在原位,直到离开。
    assert_eq!(top(cx, "zx-dt-cell-a-name"), before);
    keys(cx, "escape");
    keys(cx, "tab tab tab tab");
    assert!(top(cx, "zx-dt-cell-a-name") > before);
}

#[gpui_kit::test]
fn tab_stops_on_a_link_and_only_f2_edits_it(cx: &mut TestAppContext) {
    cx.update(zerx_ui_gpui::init);
    let state = cx.new(|_| {
        DataTableState::new(
            people(),
            vec![
                DataTableColumn::new("name")
                    .header("Name")
                    .value(|p: &Person| p.name)
                    .editable(true),
                DataTableColumn::new("site")
                    .header("Site")
                    .value(|p: &Person| format!("acme.co/{}", p.id))
                    .kind(ColumnType::Link)
                    .editable(true),
            ],
        )
        .row_id(|p: &Person| p.id)
    });
    let edits = Rc::new(RefCell::new(Vec::new()));
    let (shown, seen) = (state.clone(), edits.clone());
    let cx = open(cx, move |_, _| {
        let seen = seen.clone();
        DataTable::new("t", &shown)
            .on_cell_edit(move |edit, _, _| {
                if let Value::Text(text) = &edit.value {
                    seen.borrow_mut().push((edit.column_id.clone(), text.clone()));
                }
            })
            .into_any_element()
    });
    click(cx, "zx-dt-cell-a-name", Modifiers::none());
    // 固定的首列之后紧接着是同一行的链接:焦点停在链接上,按键不改它。
    keys(cx, "tab");
    keys(cx, "backspace");
    assert!(edits.borrow().is_empty());
    keys(cx, "f2");
    keys(cx, "backspace");
    assert_eq!(*edits.borrow(), [("site".to_owned(), "acme.co/".to_owned())]);
}

#[gpui_kit::test]
fn search_narrows_rows_and_select_all_takes_only_those(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .child(DataTableSearch::new("s", &shown).collapsible(false))
            .child(DataTable::new("t", &shown))
            .into_any_element()
    });
    click(cx, "zx-dt-search", Modifiers::none());
    cx.update(|_, cx| state.update(cx, |table, cx| table.set_search("al".into(), cx)));
    settle(cx);
    assert!(cx.debug_bounds("zx-dt-cell-n-name").is_some());
    assert!(cx.debug_bounds("zx-dt-cell-g-name").is_none());
    cx.update(|_, cx| state.update(cx, |table, cx| table.select_all(cx)));
    assert_eq!(selection(&state, cx), ["n"]);
}

#[gpui_kit::test]
fn a_saved_view_applies_its_state_and_all_restores_the_first(cx: &mut TestAppContext) {
    let state = table(cx);
    let views = cx.update(|cx| {
        let table = state.clone();
        cx.new(|cx| {
            DataTableViewsState::new(table, cx).default_views(vec![DataTableView {
                id: "old".into(),
                name: "Old".into(),
                state: DataTableViewState {
                    column_filters: vec![DataTableFilter::new(
                        "age",
                        DataTableFilterValue::Number { min: Some(40.), max: None },
                    )],
                    ..Default::default()
                },
            }])
        })
    });
    let (shown, tabs) = (state.clone(), views.clone());
    let cx = open(cx, move |_, _| {
        div()
            .child(DataTableViews::new("v", &tabs))
            .child(DataTableFilterChips::new("c", &shown))
            .child(DataTable::new("t", &shown))
            .into_any_element()
    });
    click(cx, "zx-tab-old", Modifiers::none());
    assert!(cx.debug_bounds("zx-dt-chip-age").is_some());
    assert!(cx.debug_bounds("zx-dt-cell-a-name").is_none());
    assert!(!cx.read(|cx| views.read(cx).dirty(cx)));
    click(cx, "zx-dt-chip-remove-age", Modifiers::none());
    assert!(cx.read(|cx| views.read(cx).dirty(cx)));
    click(cx, "zx-tab-__all", Modifiers::none());
    assert!(!cx.read(|cx| views.read(cx).dirty(cx)));
    assert!(cx.debug_bounds("zx-dt-cell-a-name").is_some());
}

/// 再点一次已打开的视图进改名;删除交给回调一个撤销函数,调用后视图回来。
#[gpui_kit::test]
fn renaming_a_view_keeps_every_key_and_a_deleted_view_can_be_restored(cx: &mut TestAppContext) {
    let state = table(cx);
    let views = cx.update(|cx| {
        cx.new(|cx| {
            DataTableViewsState::new(state.clone(), cx).default_views(vec![DataTableView {
                id: "old".into(),
                name: "Old".into(),
                state: Default::default(),
            }])
        })
    });
    let restore = Rc::new(RefCell::new(None));
    let (tabs, kept) = (views.clone(), restore.clone());
    let cx = open(cx, move |_, _| {
        let kept = kept.clone();
        DataTableViews::new("v", &tabs)
            .on_delete(move |_, restore, _, _| *kept.borrow_mut() = Some(restore))
            .into_any_element()
    });
    click(cx, "zx-tab-old", Modifiers::none());
    click(cx, "zx-tab-old", Modifiers::none());
    cx.simulate_input("Late");
    settle(cx);
    cx.simulate_keystrokes("enter");
    settle(cx);
    let names = |cx: &mut VisualTestContext| {
        cx.update(|_, cx| {
            let list = views.read(cx).list();
            list.iter().map(|view| view.name.to_string()).collect::<Vec<_>>()
        })
    };
    assert_eq!(names(cx), ["Late"]);

    click(cx, "zx-tab-old", Modifiers::none());
    click(cx, "zx-dt-view-delete", Modifiers::none());
    assert!(names(cx).is_empty());
    let undo = restore.borrow_mut().take().expect("删除回调带撤销函数");
    cx.update(|_, cx| undo(cx));
    assert_eq!(names(cx), ["Late"]);
}

/// 标签自己吃掉按下事件,拖动要照样换序;拖完这次松手不算点击(点已打开的标签会进改名)。
#[gpui_kit::test]
fn saved_views_reorder_by_dragging(cx: &mut TestAppContext) {
    let table = table(cx);
    let views = cx.new(|cx| {
        let view = |id: &str, name: &str| DataTableView {
            id: id.into(),
            name: name.into(),
            state: Default::default(),
        };
        DataTableViewsState::new(table.clone(), cx)
            .default_views(vec![view("one", "One"), view("two", "Two")])
    });
    let shown = views.clone();
    let cx = open(cx, move |_, _| DataTableViews::new("views", &shown).into_any_element());
    let order = |cx: &mut VisualTestContext| {
        cx.read(|cx| views.read(cx).list().iter().map(|v| v.id.clone()).collect::<Vec<_>>())
    };
    click(cx, "zx-tab-one", Modifiers::none());
    let drag = |cx: &mut VisualTestContext| {
        let from = cx.debug_bounds("zx-tab-one").expect("one").center();
        let to = cx.debug_bounds("zx-tab-two").expect("two").right_center();
        cx.simulate_mouse_move(from, None, Modifiers::none());
        cx.simulate_mouse_down(from, gpui::MouseButton::Left, Modifiers::none());
        cx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
        settle(cx);
        to
    };
    let to = drag(cx);
    assert!(cx.debug_bounds("zx-dt-view-drop").is_some());
    keys(cx, "escape");
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    settle(cx);
    assert_eq!(order(cx), ["one", "two"]);
    let to = drag(cx);
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    settle(cx);
    assert_eq!(order(cx), ["two", "one"]);
    assert!(cx.debug_bounds("zx-dt-view-rename").is_none());
    assert!(cx.debug_bounds("zx-dt-view-drop").is_none());
}

#[gpui_kit::test]
fn columns_menu_reorders_by_dragging_the_grip(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .child(div().flex().child(DataTableViewOptions::new("o", &shown)))
            .child(DataTable::new("t", &shown))
            .into_any_element()
    });
    click(cx, "zx-dt-view-options", Modifiers::none());
    let from = cx.debug_bounds("zx-dt-grip-name").expect("grip").center();
    let to = cx.debug_bounds("zx-dt-grip-age").expect("grip").center();
    cx.simulate_mouse_move(from, None, Modifiers::none());
    cx.simulate_mouse_down(from, gpui::MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
    settle(cx);
    cx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    settle(cx);
    let left = |cx: &mut VisualTestContext, selector| cx.debug_bounds(selector).expect(selector).left();
    assert!(left(cx, "zx-dt-cell-a-age") < left(cx, "zx-dt-cell-a-name"));
}

#[gpui_kit::test]
fn a_default_selection_shows_the_bar_on_first_paint(cx: &mut TestAppContext) {
    let state = table(cx);
    cx.update(|cx| state.update(cx, |state, cx| state.select_all(cx)));
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .flex()
            .flex_col()
            .child(DataTable::new("t", &shown))
            .child(DataTableSelectionBar::new("b", &shown).actions(|_: Vec<Person>| {
                vec![CommandMenuItem::new("copy", "Copy")]
            }))
            .into_any_element()
    });
    let bar = cx.debug_bounds("zx-dt-selection").expect("selection bar");
    let table = cx.debug_bounds("zx-data-table").expect("table");
    assert_eq!(table.bottom() - bar.bottom(), px(20.), "条浮在表格底边上方 20px");
}

#[gpui_kit::test]
fn the_selection_bar_appears_with_a_selection_and_clears_it(cx: &mut TestAppContext) {
    let state = table(cx);
    let shown = state.clone();
    let cx = open(cx, move |_, _| {
        div()
            .child(DataTable::new("t", &shown))
            .child(DataTableSelectionBar::new("b", &shown))
            .into_any_element()
    });
    assert!(cx.debug_bounds("zx-dt-selection").is_none());
    click(cx, "zx-dt-cell-g-__select", Modifiers::none());
    assert!(cx.debug_bounds("zx-dt-selection").is_some());
    click(cx, "zx-dt-selection-clear", Modifiers::none());
    assert!(selection(&state, cx).is_empty());
    assert!(cx.debug_bounds("zx-dt-selection").is_none());
}
