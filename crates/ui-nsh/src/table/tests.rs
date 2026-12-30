use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};

use super::*;
use crate::theme::Size;

const SETTLE: Duration = Duration::from_millis(600);
/// 测试窗口宽 390,表格要整张在里面。
const WIDTH: f32 = 360.0;

fn line(value: &'static str, id: &'static str) -> impl IntoElement {
    text(value).test_id(id)
}

fn members(size: Size) -> impl IntoElement {
    view().w(px(WIDTH)).child(
        table()
            .size(size)
            .child(
                table_header().child(
                    table_row()
                        .child(table_head().child(line("Name", "h-name")))
                        .child(table_head().child(line("Role", "h-role")))
                        .child(
                            table_head()
                                .align(TableAlign::End)
                                .child(line("Amount", "h-amount")),
                        ),
                ),
            )
            .child(
                table_body()
                    .child(
                        table_row()
                            .index(0)
                            .child(table_cell().child(line("Ada Lovelace", "name-0")))
                            .child(table_cell().child(line("Engineer", "role-0")))
                            .child(
                                table_cell()
                                    .align(TableAlign::End)
                                    .child(line("$1", "amount-0")),
                            ),
                    )
                    .child(
                        table_row()
                            .index(1)
                            .child(table_cell().child(line("Grace Hopper", "name-1")))
                            .child(table_cell().child(line("Designer", "role-1")))
                            .child(
                                table_cell()
                                    .align(TableAlign::End)
                                    .child(line("$2", "amount-1")),
                            ),
                    ),
            ),
    )
}

#[component]
fn DefaultApp() -> impl IntoElement {
    view().items_start().child(members(Size::Default))
}

#[component]
fn CompactApp() -> impl IntoElement {
    view().items_start().child(members(Size::Compact))
}

#[component]
fn EmptyApp() -> impl IntoElement {
    view().items_start().w(px(WIDTH)).child(
        table().child(table_body().child(table_empty().columns(3).title("No members yet"))),
    )
}

fn start<T: Component>() -> Headless
where
    T::Props: Default,
{
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<T>())
    })
    .unwrap();
    app.fast_forward(SETTLE).unwrap();
    app
}

fn bounds(app: &Headless, id: &str) -> Bounds<Points> {
    app.screen()
        .layout(&format!("id:{id}"))
        .unwrap()
        .unwrap_or_else(|| panic!("{id} is not on screen"))
        .bounds
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 1.0, "{actual} != {expected}");
}

#[test]
fn columns_line_up_across_rows_and_fill_the_table() {
    let app = start::<DefaultApp>();
    let role = bounds(&app, "h-role").origin.x.0;
    close(bounds(&app, "role-0").origin.x.0, role);
    close(bounds(&app, "role-1").origin.x.0, role);
    // 行尾对齐的列贴着右内边距,说明富余宽度分完了
    for id in ["h-amount", "amount-0", "amount-1"] {
        let at = bounds(&app, id);
        close(at.origin.x.0 + at.size.width.0, WIDTH - 12.0);
    }
}

#[test]
fn rows_are_one_rule_taller_than_the_cell() {
    for (app, pitch) in [(start::<DefaultApp>(), 37.0), (start::<CompactApp>(), 29.0)] {
        let first = bounds(&app, "name-0").origin.y.0;
        close(bounds(&app, "name-1").origin.y.0 - first, pitch);
        close(first - bounds(&app, "h-name").origin.y.0, pitch);
    }
}

#[test]
fn an_empty_body_holds_three_rows_and_centers_its_title() {
    let app = start::<EmptyApp>();
    let title = app
        .screen()
        .layout("No members yet")
        .unwrap()
        .unwrap()
        .bounds;
    close(title.origin.x.0 + title.size.width.0 / 2.0, WIDTH / 2.0);
    close(title.origin.y.0 + title.size.height.0 / 2.0, 3.0 * 37.0 / 2.0);
}
