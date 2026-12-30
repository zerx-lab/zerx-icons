//! Badge 是纯展示:文字照写,不进 Tab 序,换变体不丢内容。

use std::time::{Duration, SystemTime};

use nsh_core::platform::Os;
use nsh_core::prelude::*;
use nsh_engine::{Clock, EngineConfig, Environment};
use nsh_testing::{Headless, windowed_root};
use zerx_ui_nsh::badge::{BadgeVariant, badge};

#[component]
fn VariantApp() -> impl IntoElement {
    let variant = signal(BadgeVariant::Solid);
    view()
        .items_start()
        .child(badge().variant(move || variant.get()).child("Stable"))
        .child(text("next").on_press(move || {
            variant.update(|variant| {
                *variant = match *variant {
                    BadgeVariant::Solid => BadgeVariant::Dot,
                    BadgeVariant::Dot => BadgeVariant::Ghost,
                    BadgeVariant::Ghost => BadgeVariant::Solid,
                }
            })
        }))
}

#[test]
fn label_stays_through_variant_changes_and_is_not_a_control() {
    let mut app = Headless::start(EngineConfig {
        environment: Environment {
            os: Os::Linux,
            ..Environment::default()
        },
        clock: Clock::manual(SystemTime::UNIX_EPOCH),
        ..EngineConfig::new(windowed_root::<VariantApp>())
    })
    .unwrap();
    app.fast_forward(Duration::from_millis(300)).unwrap();
    for _ in 0..3 {
        assert!(app.shows("Stable"));
        assert_eq!(app.screen().count("role:button").unwrap(), 0);
        app.press("next").unwrap();
    }
}
