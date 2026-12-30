//! 期望值由 `packages/ui-core/src/components/color.ts` 同样的输入算出。

use super::*;

fn parsed(input: &str) -> Hsva {
    parse_hsva(input, 0.0).unwrap_or_else(|| panic!("解析不了 {input}"))
}

fn all(color: Hsva) -> [String; 4] {
    ColorFormat::ALL.map(|format| format_color(color, format, None))
}

#[test]
fn every_format_of_every_edge_color_matches_the_web_core() {
    #[rustfmt::skip]
    let table: [(&str, [&str; 4]); 12] = [
        ("#000000", ["#000000", "rgb(0, 0, 0)", "hsl(0, 0%, 0%)", "oklch(0.0% 0.000 0.0)"]),
        ("#FFFFFF", ["#ffffff", "rgb(255, 255, 255)", "hsl(0, 0%, 100%)", "oklch(100.0% 0.000 0.0)"]),
        ("#808080", ["#808080", "rgb(128, 128, 128)", "hsl(0, 0%, 50%)", "oklch(60.0% 0.000 0.0)"]),
        ("rgba(10,20,30,0)", ["#0a141e00", "rgba(10, 20, 30, 0)", "hsla(210, 50%, 8%, 0)", "oklch(18.7% 0.025 249.3 / 0)"]),
        ("#6B97FF", ["#6b97ff", "rgb(107, 151, 255)", "hsl(222, 100%, 71%)", "oklch(69.3% 0.161 265.2)"]),
        ("#FF3B30", ["#ff3b30", "rgb(255, 59, 48)", "hsl(3, 100%, 59%)", "oklch(65.4% 0.232 28.7)"]),
        ("#f0f8", ["#ff00ff88", "rgba(255, 0, 255, 0.533)", "hsla(300, 100%, 50%, 0.533)", "oklch(70.2% 0.322 328.4 / 0.533)"]),
        ("rgb(100% 0% 0% / 50%)", ["#ff000080", "rgba(255, 0, 0, 0.5)", "hsla(0, 100%, 50%, 0.5)", "oklch(62.8% 0.258 29.2 / 0.5)"]),
        ("hsl(210, 50%, 40%)", ["#336699", "rgb(51, 102, 153)", "hsl(210, 50%, 40%)", "oklch(49.9% 0.099 250.4)"]),
        ("oklch(62.8% 0.258 29.2)", ["#ff0000", "rgb(255, 0, 0)", "hsl(0, 100%, 50%)", "oklch(62.8% 0.258 29.2)"]),
        // 超出色域按通道裁剪
        ("oklch(0.9 0.4 150)", ["#00ff00", "rgb(0, 255, 0)", "hsl(120, 100%, 50%)", "oklch(86.6% 0.295 142.5)"]),
        ("hsla(120,0%,50%,.25)", ["#80808040", "rgba(128, 128, 128, 0.25)", "hsla(120, 0%, 50%, 0.25)", "oklch(60.0% 0.000 0.0 / 0.25)"]),
    ];
    for (input, expected) in table {
        assert_eq!(all(parsed(input)), expected, "{input}");
    }
}

#[test]
fn unparseable_text_is_rejected_and_named_colors_only_through_css() {
    for bad in ["", "#12", "#12345", "red", "rgb(1,2)", "rgb(1,2,3,4,5)", "hsl(a,b,c)", "rgb((1,2,3))"] {
        assert_eq!(parse_color(bad), None, "{bad}");
    }
    let red = pick_color(parsed("#000000"), "red").unwrap();
    assert_eq!(format_hex(red.color, false), "#ff0000");
    assert!(pick_color(parsed("#000000"), "not-a-color").is_none());
}

#[test]
fn gray_keeps_the_hue_it_had() {
    let blue = parsed("#6B97FF");
    for gray in ["#000000", "#ffffff", "#808080", "hsl(0, 0%, 40%)"] {
        let next = pick_color(blue, gray).unwrap();
        assert_eq!(next.color.h, blue.h, "{gray}");
    }
}

#[test]
fn channel_edits_match_the_web_core() {
    let start = ColorState {
        color: parsed("#6B97FF"),
        ok_hue: None,
    };
    let [_, chroma, _, _] = color_channels(ColorFormat::Oklch) else {
        panic!("OKLCH 有四个通道")
    };
    // 色度调到 0 再调回来,色相不变
    let gray = set_channel(start, chroma, 0.0);
    assert_eq!(
        format_color(gray.color, ColorFormat::Oklch, gray.ok_hue),
        "oklch(69.3% 0.000 265.2)"
    );
    assert_eq!(format_hex(gray.color, false), "#9c9c9c");
    let back = set_channel(gray, chroma, 0.1);
    assert_eq!(
        format_color(back.color, ColorFormat::Oklch, back.ok_hue),
        "oklch(69.3% 0.100 265.2)"
    );
    assert_eq!(format_hex(back.color, false), "#7e9bdb");

    let [hue, _, lightness, _] = color_channels(ColorFormat::Hsl) else {
        panic!("HSL 有四个通道")
    };
    let turned = set_channel(start, hue, 361.0);
    assert_eq!(format_hsl(turned.color), "hsl(1, 100%, 71%)");
    assert_eq!(channel_value(set_channel(start, hue, 360.0).color, Channel::HslH, None), 360.0);
    let black = set_channel(start, lightness, 0.0);
    assert_eq!(format_hsl(black.color), "hsl(222, 0%, 0%)");

    let [red, _, _, alpha] = color_channels(ColorFormat::Rgb) else {
        panic!("RGB 有四个通道")
    };
    assert_eq!(format_rgb(set_channel(start, red, 300.0).color), "rgb(255, 151, 255)");
    assert_eq!(
        format_rgb(set_channel(start, alpha, -5.0).color),
        "rgba(107, 151, 255, 0)"
    );
}

#[test]
fn wrapping_channels_wrap_and_the_rest_clamp() {
    let [hue, saturation, ..] = color_channels(ColorFormat::Hsl) else {
        panic!("HSL 有四个通道")
    };
    assert_eq!(limit_channel(361.0, hue), 1.0);
    assert_eq!(limit_channel(-1.0, hue), 359.0);
    assert_eq!(limit_channel(360.0, hue), 360.0);
    assert_eq!(limit_channel(130.0, saturation), 100.0);
    assert_eq!(limit_channel(-3.0, saturation), 0.0);
}

#[test]
fn a_controlled_echo_is_not_reparsed_and_a_new_value_is() {
    let mut model = ColorModel::new("#6B97FF");
    let exact = Hsva {
        h: 123.4,
        s: 0.0,
        v: 0.5,
        a: 1.0,
    };
    let sent = model.change(
        ColorState {
            color: exact,
            ok_hue: Some(12.0),
        },
        ColorFormat::Hex,
    );
    // 自己发出的字符串回传:灰色的色相和黏性色相都保住
    model.sync(&sent.into());
    assert_eq!(model.state.color, exact);
    assert_eq!(model.state.ok_hue, Some(12.0));
    // 解析不了的忽略
    model.sync(&"nonsense".into());
    assert_eq!(model.state.color, exact);
    model.sync(&"#000000".into());
    assert_eq!(model.state.color.v, 0.0);
    assert_eq!(model.state.color.h, 123.4);
    assert_eq!(model.state.ok_hue, None);
}

#[test]
fn an_unparseable_initial_value_starts_from_red() {
    let model = ColorModel::new("nope");
    assert_eq!(format_hex(model.state.color, false), "#ff0000");
}

#[test]
fn swatches_compare_normalized() {
    let white = parsed("#ffffff");
    for same in ["#FFF", "#ffffffff", "rgb(255,255,255)", "white"] {
        assert!(swatch_selected(white, same), "{same}");
    }
    assert!(!swatch_selected(white, "rgba(255,255,255,0.5)"));
}

#[test]
fn the_change_payload_carries_every_writing() {
    let payload = parsed_color(ColorState {
        color: parsed("rgba(255, 0, 0, 0.5)"),
        ok_hue: None,
    });
    assert_eq!(
        (payload.r, payload.g, payload.b, payload.a),
        (255, 0, 0, 0.5)
    );
    assert_eq!(payload.hex, "#ff000080");
    assert_eq!(payload.hsl, "hsla(0, 100%, 50%, 0.5)");
    assert_eq!(payload.oklch, "oklch(62.8% 0.258 29.2 / 0.5)");
}
