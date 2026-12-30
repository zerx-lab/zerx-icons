use brayer::ui::{Document, gfx::gpu::shader::Wgsl};

use super::{Clock, EffectIcon, ZerxEffect, effects::ALL, gpu::source};

#[test]
fn every_effect_compiles() {
    for &effect in ALL {
        Wgsl::parse(effect.name, &source(effect)).unwrap_or_else(|error| panic!("{}: {error}", effect.name));
    }
}

#[test]
fn time_moves_only_while_playing_and_skips_gaps() {
    let options = EffectIcon::new(ZerxEffect::SpectrumOrb).options;
    let mut clock = Clock::new(options);
    let start = clock.time;
    clock.advance(options, true, 1000.0);
    assert_eq!(clock.time, start);
    clock.advance(options, true, 1050.0);
    assert!((clock.time - start - 0.05).abs() < 1e-9);
    clock.advance(options, false, 1100.0);
    assert!((clock.time - start - 0.05).abs() < 1e-9);
    // 滚出视野十秒后回来,只前进一小步。
    clock.advance(options, true, 11_100.0);
    assert!((clock.time - start - 0.15).abs() < 1e-9);
}

#[test]
fn switching_the_effect_starts_over() {
    let options = EffectIcon::new(ZerxEffect::SpectrumOrb).options;
    let mut clock = Clock::new(options);
    clock.advance(options, true, 0.0);
    clock.advance(options, true, 80.0);
    let next = EffectIcon::new(ZerxEffect::SilkOrb).options;
    clock.advance(next, true, 96.0);
    assert_eq!(clock.time, next.effect.still);
}

#[test]
#[should_panic(expected = "没有参数 strand")]
fn unknown_params_are_rejected() {
    let _ = EffectIcon::new(ZerxEffect::SpectrumOrb).param("strand", 1.0);
}

#[test]
fn mounts_with_a_size_and_a_label() {
    let mut doc = Document::new();
    let body = doc.body();
    let root = doc.mount_component::<EffectIcon>(body, EffectIcon::new(ZerxEffect::SilkOrb).size(64.0).label("正在思考"));
    let label = doc.attr(root, "aria-label").and_then(|label| label.text()).map(|label| label.into_owned());
    assert_eq!(label.as_deref(), Some("正在思考"));
}
