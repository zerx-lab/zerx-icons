// 由 compiler/emit/tokens.ts 根据 tokens/tokens.json 生成,不要手改。
//! 设计 token。颜色是 `0xRRGGBBAA`,长度是逻辑像素。
#![allow(dead_code)]

use std::time::Duration;

/// 一层阴影,含义同 CSS 的 `box-shadow`。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shadow {
    pub inset: bool,
    pub x: f32,
    pub y: f32,
    pub blur: f32,
    pub spread: f32,
    pub color: u32,
}

/// 一个主题的颜色与阴影。`overlay` 只用 RGB,alpha 由使用处决定;阴影层按 CSS 顺序,第一层在最上面。
/// `accent` 及由它混出的颜色按默认强调色算好,换强调色时要在运行时重算。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Palette {
    pub surface_1: u32,
    pub surface_2: u32,
    pub surface_3: u32,
    pub surface_4: u32,
    pub surface_5: u32,
    pub surface_6: u32,
    pub surface_7: u32,
    pub surface_8: u32,
    pub background: u32,
    pub foreground: u32,
    pub muted: u32,
    pub muted_foreground: u32,
    pub neutral: u32,
    pub selected: u32,
    pub hover: u32,
    pub active: u32,
    pub tint: u32,
    pub tint_hover: u32,
    pub border: u32,
    pub input: u32,
    pub ring: u32,
    pub accent: u32,
    pub focus_ring: u32,
    pub destructive: u32,
    pub destructive_light: u32,
    pub info: u32,
    pub success: u32,
    pub warning: u32,
    pub checker_a: u32,
    pub checker_b: u32,
    pub primary_hover: u32,
    pub primary_active: u32,
    pub destructive_tint: u32,
    pub destructive_tint_hover: u32,
    pub destructive_tint_foreground: u32,
    pub bubble: u32,
    pub badge_accent_bg: u32,
    pub badge_accent_fg: u32,
    pub badge_accent_dot: u32,
    pub badge_gray_bg: u32,
    pub badge_gray_fg: u32,
    pub badge_gray_dot: u32,
    pub badge_red_bg: u32,
    pub badge_red_fg: u32,
    pub badge_red_dot: u32,
    pub badge_orange_bg: u32,
    pub badge_orange_fg: u32,
    pub badge_orange_dot: u32,
    pub badge_amber_bg: u32,
    pub badge_amber_fg: u32,
    pub badge_amber_dot: u32,
    pub badge_yellow_bg: u32,
    pub badge_yellow_fg: u32,
    pub badge_yellow_dot: u32,
    pub badge_lime_bg: u32,
    pub badge_lime_fg: u32,
    pub badge_lime_dot: u32,
    pub badge_green_bg: u32,
    pub badge_green_fg: u32,
    pub badge_green_dot: u32,
    pub badge_emerald_bg: u32,
    pub badge_emerald_fg: u32,
    pub badge_emerald_dot: u32,
    pub badge_teal_bg: u32,
    pub badge_teal_fg: u32,
    pub badge_teal_dot: u32,
    pub badge_cyan_bg: u32,
    pub badge_cyan_fg: u32,
    pub badge_cyan_dot: u32,
    pub badge_blue_bg: u32,
    pub badge_blue_fg: u32,
    pub badge_blue_dot: u32,
    pub badge_indigo_bg: u32,
    pub badge_indigo_fg: u32,
    pub badge_indigo_dot: u32,
    pub badge_violet_bg: u32,
    pub badge_violet_fg: u32,
    pub badge_violet_dot: u32,
    pub badge_purple_bg: u32,
    pub badge_purple_fg: u32,
    pub badge_purple_dot: u32,
    pub badge_fuchsia_bg: u32,
    pub badge_fuchsia_fg: u32,
    pub badge_fuchsia_dot: u32,
    pub badge_pink_bg: u32,
    pub badge_pink_fg: u32,
    pub badge_pink_dot: u32,
    pub badge_rose_bg: u32,
    pub badge_rose_fg: u32,
    pub badge_rose_dot: u32,
    pub code_plain: u32,
    pub code_keyword: u32,
    pub code_string: u32,
    pub code_comment: u32,
    pub code_number: u32,
    pub code_constant: u32,
    pub code_property: u32,
    pub code_function: u32,
    pub code_type: u32,
    pub code_attribute: u32,
    pub code_tag: u32,
    pub code_variable: u32,
    pub shimmer_base: u32,
    pub shimmer_highlight: u32,
    pub overlay: u32,
    pub shadow_1: &'static [Shadow],
    pub shadow_2: &'static [Shadow],
    pub shadow_3: &'static [Shadow],
    pub shadow_4: &'static [Shadow],
    pub shadow_5: &'static [Shadow],
    pub shadow_6: &'static [Shadow],
    pub shadow_7: &'static [Shadow],
    pub shadow_8: &'static [Shadow],
    pub shadow_2_inset: &'static [Shadow],
    pub shadow_3_inset: &'static [Shadow],
}

#[rustfmt::skip]
impl Palette {
    pub const LIGHT: Palette = Palette {
        surface_1: 0xFAFAFAFF,
        surface_2: 0xFCFCFCFF,
        surface_3: 0xFFFFFFFF,
        surface_4: 0xFFFFFFFF,
        surface_5: 0xFFFFFFFF,
        surface_6: 0xFFFFFFFF,
        surface_7: 0xFFFFFFFF,
        surface_8: 0xFFFFFFFF,
        background: 0xFAFAFAFF,
        foreground: 0x171717FF,
        muted: 0xF4F4F5FF,
        muted_foreground: 0x737373FF,
        neutral: 0xE5E5E5FF,
        selected: 0xD4D4D4FF,
        hover: 0x0000000A,
        active: 0x00000012,
        tint: 0x00000014,
        tint_hover: 0x00000011,
        border: 0x1717171F,
        input: 0xE5E5E5FF,
        ring: 0xE5E5E5FF,
        accent: 0x6B97FFFF,
        focus_ring: 0x6B97FFFF,
        destructive: 0xEF4444FF,
        destructive_light: 0xFEF2F2FF,
        info: 0x3B82F6FF,
        success: 0x22C55EFF,
        warning: 0xF59E0BFF,
        checker_a: 0xBBBBBBFF,
        checker_b: 0xFFFFFFFF,
        primary_hover: 0x292929FF,
        primary_active: 0x3D3D3DFF,
        destructive_tint: 0xFB2C3626,
        destructive_tint_hover: 0xFB2C3640,
        destructive_tint_foreground: 0xC10007FF,
        bubble: 0xEEEEEEFF,
        badge_accent_bg: 0xE5EBFBFF,
        badge_accent_fg: 0x171717FF,
        badge_accent_dot: 0x6B97FFFF,
        badge_gray_bg: 0xE5E5E5FF,
        badge_gray_fg: 0x171717FF,
        badge_gray_dot: 0x737373FF,
        badge_red_bg: 0xF8DFDFFF,
        badge_red_fg: 0x171717FF,
        badge_red_dot: 0xEF4444FF,
        badge_orange_bg: 0xFAE6D8FF,
        badge_orange_fg: 0x171717FF,
        badge_orange_dot: 0xF97316FF,
        badge_amber_bg: 0xF9ECD6FF,
        badge_amber_fg: 0x171717FF,
        badge_amber_dot: 0xF59E0BFF,
        badge_yellow_bg: 0xF8EFD6FF,
        badge_yellow_fg: 0x171717FF,
        badge_yellow_dot: 0xEAB308FF,
        badge_lime_bg: 0xE8F3D8FF,
        badge_lime_fg: 0x171717FF,
        badge_lime_dot: 0x84CC16FF,
        badge_green_bg: 0xDAF2E3FF,
        badge_green_fg: 0x171717FF,
        badge_green_dot: 0x22C55EFF,
        badge_emerald_bg: 0xD7F0E8FF,
        badge_emerald_fg: 0x171717FF,
        badge_emerald_dot: 0x10B981FF,
        badge_teal_bg: 0xD7F0EDFF,
        badge_teal_fg: 0x171717FF,
        badge_teal_dot: 0x14B8A6FF,
        badge_cyan_bg: 0xD5F0F4FF,
        badge_cyan_fg: 0x171717FF,
        badge_cyan_dot: 0x06B6D4FF,
        badge_blue_bg: 0xDDE8F9FF,
        badge_blue_fg: 0x171717FF,
        badge_blue_dot: 0x3B82F6FF,
        badge_indigo_bg: 0xE3E4F9FF,
        badge_indigo_fg: 0x171717FF,
        badge_indigo_dot: 0x6366F1FF,
        badge_violet_bg: 0xE9E2F9FF,
        badge_violet_fg: 0x171717FF,
        badge_violet_dot: 0x8B5CF6FF,
        badge_purple_bg: 0xEEE1FAFF,
        badge_purple_fg: 0x171717FF,
        badge_purple_dot: 0xA855F7FF,
        badge_fuchsia_bg: 0xF5DFF8FF,
        badge_fuchsia_fg: 0x171717FF,
        badge_fuchsia_dot: 0xD946EFFF,
        badge_pink_bg: 0xF8DFEBFF,
        badge_pink_fg: 0x171717FF,
        badge_pink_dot: 0xEC4899FF,
        badge_rose_bg: 0xF9DEE3FF,
        badge_rose_fg: 0x171717FF,
        badge_rose_dot: 0xF43F5EFF,
        code_plain: 0x171717FF,
        code_keyword: 0xD73A49FF,
        code_string: 0x032F62FF,
        code_comment: 0x6A737DFF,
        code_number: 0x005CC5FF,
        code_constant: 0x005CC5FF,
        code_property: 0x005CC5FF,
        code_function: 0x6F42C1FF,
        code_type: 0x6F42C1FF,
        code_attribute: 0x6F42C1FF,
        code_tag: 0x22863AFF,
        code_variable: 0xE36209FF,
        shimmer_base: 0xA3A3A3FF,
        shimmer_highlight: 0x525252FF,
        overlay: 0x000000FF,
        shadow_1: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
        ],
        shadow_2: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
        ],
        shadow_3: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
        ],
        shadow_4: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000000F },
        ],
        shadow_5: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000000F },
        ],
        shadow_6: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 24.0, blur: 24.0, spread: -12.0, color: 0x0000000F },
        ],
        shadow_7: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 24.0, blur: 24.0, spread: -12.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 48.0, blur: 48.0, spread: -24.0, color: 0x0000000F },
        ],
        shadow_8: &[
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 24.0, blur: 24.0, spread: -12.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 48.0, blur: 48.0, spread: -24.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 96.0, blur: 96.0, spread: -48.0, color: 0x0000000F },
        ],
        shadow_2_inset: &[
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
        ],
        shadow_3_inset: &[
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000000F },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000000F },
        ],
    };

    pub const DARK: Palette = Palette {
        surface_1: 0x171717FF,
        surface_2: 0x1E1E1EFF,
        surface_3: 0x252525FF,
        surface_4: 0x2C2C2CFF,
        surface_5: 0x333333FF,
        surface_6: 0x3A3A3AFF,
        surface_7: 0x414141FF,
        surface_8: 0x484848FF,
        background: 0x171717FF,
        foreground: 0xF5F5F5FF,
        muted: 0x1E1E1EFF,
        muted_foreground: 0xA3A3A3FF,
        neutral: 0x525252FF,
        selected: 0x525252FF,
        hover: 0xFFFFFF0F,
        active: 0xFFFFFF1A,
        tint: 0xFFFFFF40,
        tint_hover: 0xFFFFFF33,
        border: 0xF5F5F51F,
        input: 0x404040FF,
        ring: 0x404040FF,
        accent: 0x6B97FFFF,
        focus_ring: 0x6B97FFFF,
        destructive: 0xFCA5A5FF,
        destructive_light: 0x450A0AFF,
        info: 0x93C5FDFF,
        success: 0x86EFACFF,
        warning: 0xFCD34DFF,
        checker_a: 0x1F1F1FFF,
        checker_b: 0x2A2A2AFF,
        primary_hover: 0xDCDCDCFF,
        primary_active: 0xC3C3C3FF,
        destructive_tint: 0xFB2C3633,
        destructive_tint_hover: 0xFB2C364D,
        destructive_tint_foreground: 0xFF6467FF,
        bubble: 0x363636FF,
        badge_accent_bg: 0x242A3AFF,
        badge_accent_fg: 0xF5F5F5FF,
        badge_accent_dot: 0x6B97FFFF,
        badge_gray_bg: 0x525252FF,
        badge_gray_fg: 0xF5F5F5FF,
        badge_gray_dot: 0xA3A3A3FF,
        badge_red_bg: 0x371E1EFF,
        badge_red_fg: 0xF5F5F5FF,
        badge_red_dot: 0xEF4444FF,
        badge_orange_bg: 0x392517FF,
        badge_orange_fg: 0xF5F5F5FF,
        badge_orange_dot: 0xF97316FF,
        badge_amber_bg: 0x382B15FF,
        badge_amber_fg: 0xF5F5F5FF,
        badge_amber_dot: 0xF59E0BFF,
        badge_yellow_bg: 0x372E15FF,
        badge_yellow_fg: 0xF5F5F5FF,
        badge_yellow_dot: 0xEAB308FF,
        badge_lime_bg: 0x273217FF,
        badge_lime_fg: 0xF5F5F5FF,
        badge_lime_dot: 0x84CC16FF,
        badge_green_bg: 0x193122FF,
        badge_green_fg: 0xF5F5F5FF,
        badge_green_dot: 0x22C55EFF,
        badge_emerald_bg: 0x162F27FF,
        badge_emerald_fg: 0xF5F5F5FF,
        badge_emerald_dot: 0x10B981FF,
        badge_teal_bg: 0x172F2CFF,
        badge_teal_fg: 0xF5F5F5FF,
        badge_teal_dot: 0x14B8A6FF,
        badge_cyan_bg: 0x142F33FF,
        badge_cyan_fg: 0xF5F5F5FF,
        badge_cyan_dot: 0x06B6D4FF,
        badge_blue_bg: 0x1C2738FF,
        badge_blue_fg: 0xF5F5F5FF,
        badge_blue_dot: 0x3B82F6FF,
        badge_indigo_bg: 0x222338FF,
        badge_indigo_fg: 0xF5F5F5FF,
        badge_indigo_dot: 0x6366F1FF,
        badge_violet_bg: 0x282138FF,
        badge_violet_fg: 0xF5F5F5FF,
        badge_violet_dot: 0x8B5CF6FF,
        badge_purple_bg: 0x2D2039FF,
        badge_purple_fg: 0xF5F5F5FF,
        badge_purple_dot: 0xA855F7FF,
        badge_fuchsia_bg: 0x341E37FF,
        badge_fuchsia_fg: 0xF5F5F5FF,
        badge_fuchsia_dot: 0xD946EFFF,
        badge_pink_bg: 0x371E2BFF,
        badge_pink_fg: 0xF5F5F5FF,
        badge_pink_dot: 0xEC4899FF,
        badge_rose_bg: 0x381D22FF,
        badge_rose_fg: 0xF5F5F5FF,
        badge_rose_dot: 0xF43F5EFF,
        code_plain: 0xF5F5F5FF,
        code_keyword: 0xF97583FF,
        code_string: 0x9ECBFFFF,
        code_comment: 0x6A737DFF,
        code_number: 0x79B8FFFF,
        code_constant: 0x79B8FFFF,
        code_property: 0x79B8FFFF,
        code_function: 0xB392F0FF,
        code_type: 0xB392F0FF,
        code_attribute: 0xB392F0FF,
        code_tag: 0x85E89DFF,
        code_variable: 0xFFAB70FF,
        shimmer_base: 0x525252FF,
        shimmer_highlight: 0xA3A3A3FF,
        overlay: 0xFFFFFFFF,
        shadow_1: &[
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF05 },
        ],
        shadow_2: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF03 },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF05 },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
        ],
        shadow_3: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF05 },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF05 },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000001F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
        ],
        shadow_4: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF05 },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF0A },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x00000024 },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000002E },
        ],
        shadow_5: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF0A },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF0A },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x00000029 },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000002E },
        ],
        shadow_6: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF0A },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF0F },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 24.0, blur: 24.0, spread: -12.0, color: 0x0000002E },
        ],
        shadow_7: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF0F },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF0F },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x00000033 },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 24.0, blur: 24.0, spread: -12.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 48.0, blur: 48.0, spread: -24.0, color: 0x0000002E },
        ],
        shadow_8: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF0F },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF0F },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x00000038 },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 6.0, blur: 6.0, spread: -3.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 12.0, blur: 12.0, spread: -6.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 24.0, blur: 24.0, spread: -12.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 48.0, blur: 48.0, spread: -24.0, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 96.0, blur: 96.0, spread: -48.0, color: 0x0000002E },
        ],
        shadow_2_inset: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF03 },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF05 },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
        ],
        shadow_3_inset: &[
            Shadow { inset: true, x: 0.0, y: 1.0, blur: 0.0, spread: 0.0, color: 0xFFFFFF05 },
            Shadow { inset: true, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0xFFFFFF05 },
            Shadow { inset: false, x: 0.0, y: 0.0, blur: 0.0, spread: 1.0, color: 0x0000001F },
            Shadow { inset: false, x: 0.0, y: 1.0, blur: 1.0, spread: -0.5, color: 0x0000002E },
            Shadow { inset: false, x: 0.0, y: 3.0, blur: 3.0, spread: -1.5, color: 0x0000002E },
        ],
    };

    /// `level` 从 1 到 8,超出范围取最近的一级。
    pub const fn surface(&self, level: u8) -> u32 {
        match level {
            0 | 1 => self.surface_1,
            2 => self.surface_2,
            3 => self.surface_3,
            4 => self.surface_4,
            5 => self.surface_5,
            6 => self.surface_6,
            7 => self.surface_7,
            _ => self.surface_8,
        }
    }

    /// `level` 从 1 到 8,超出范围取最近的一级。
    pub const fn shadow(&self, level: u8) -> &'static [Shadow] {
        match level {
            0 | 1 => self.shadow_1,
            2 => self.shadow_2,
            3 => self.shadow_3,
            4 => self.shadow_4,
            5 => self.shadow_5,
            6 => self.shadow_6,
            7 => self.shadow_7,
            _ => self.shadow_8,
        }
    }
}

/// 一级字号与行高。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeRole {
    pub size: f32,
    pub line_height: f32,
}

/// 一档尺寸。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sizes {
    pub control: f32,
    pub icon: f32,
    pub pad_control: f32,
    pub pad_row: f32,
    pub gap: f32,
    pub segment_item: f32,
    pub segment_pad: f32,
    pub touch_field: f32,
    pub display: TypeRole,
    pub title: TypeRole,
    pub subtitle: TypeRole,
    pub body: TypeRole,
    pub caption: TypeRole,
    pub micro: TypeRole,
}

#[rustfmt::skip]
impl Sizes {
    pub const DEFAULT: Sizes = Sizes {
        control: 36.0,
        icon: 16.0,
        pad_control: 12.0,
        pad_row: 8.0,
        gap: 8.0,
        segment_item: 28.0,
        segment_pad: 4.0,
        touch_field: 16.0,
        display: TypeRole { size: 28.0, line_height: 34.0 },
        title: TypeRole { size: 16.0, line_height: 22.0 },
        subtitle: TypeRole { size: 14.0, line_height: 20.0 },
        body: TypeRole { size: 13.0, line_height: 20.0 },
        caption: TypeRole { size: 12.0, line_height: 16.0 },
        micro: TypeRole { size: 11.0, line_height: 14.0 },
    };

    pub const COMPACT: Sizes = Sizes {
        control: 28.0,
        icon: 14.0,
        pad_control: 10.0,
        pad_row: 6.0,
        gap: 4.0,
        segment_item: 24.0,
        segment_pad: 2.0,
        touch_field: 16.0,
        display: TypeRole { size: 24.0, line_height: 30.0 },
        title: TypeRole { size: 15.0, line_height: 20.0 },
        subtitle: TypeRole { size: 13.0, line_height: 18.0 },
        body: TypeRole { size: 12.0, line_height: 18.0 },
        caption: TypeRole { size: 11.0, line_height: 14.0 },
        micro: TypeRole { size: 10.0, line_height: 12.0 },
    };
}

/// 一种圆角风格。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radii {
    pub item: f32,
    pub control: f32,
    pub container: f32,
    pub focus: f32,
    pub merged: f32,
    pub key: f32,
}

#[rustfmt::skip]
impl Radii {
    pub const SHARP: Radii = Radii {
        item: 1.0,
        control: 1.0,
        container: 1.0,
        focus: 3.0,
        merged: 1.0,
        key: 2.0,
    };

    pub const ROUNDED: Radii = Radii {
        item: 8.0,
        control: 8.0,
        container: 12.0,
        focus: 10.0,
        merged: 8.0,
        key: 2.0,
    };

    pub const PILL: Radii = Radii {
        item: 20.0,
        control: 20.0,
        container: 24.0,
        focus: 22.0,
        merged: 16.0,
        key: 2.0,
    };
}

/// 字重与配套的光学尺寸,对应 `wght`、`opsz` 两个可变轴。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontWeight {
    pub wght: f32,
    pub opsz: f32,
}

#[rustfmt::skip]
impl FontWeight {
    pub const NORMAL: FontWeight = FontWeight {
        wght: 400.0,
        opsz: 14.0,
    };

    pub const SEMIBOLD: FontWeight = FontWeight {
        wght: 550.0,
        opsz: 18.0,
    };

    pub const BOLD: FontWeight = FontWeight {
        wght: 700.0,
        opsz: 25.0,
    };
}

/// 一档动效。`duration`、`bounce` 按 `motion` 库的定义,弹簧在 `duration` 时停稳,不能当 SwiftUI 的同名参数用;
/// `stiffness`、`damping` 是换算好的质量为 1 的物理参数。`exit` 是退场时长,配 [`EASE_EXIT`]。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub duration: Duration,
    pub bounce: f32,
    pub exit: Duration,
    pub stiffness: f32,
    pub damping: f32,
}

#[rustfmt::skip]
impl Spring {
    pub const FAST: Spring = Spring {
        duration: Duration::from_millis(80),
        bounce: 0.0,
        exit: Duration::from_millis(60),
        stiffness: 13321.24,
        damping: 230.84,
    };

    pub const MODERATE: Spring = Spring {
        duration: Duration::from_millis(160),
        bounce: 0.0,
        exit: Duration::from_millis(120),
        stiffness: 3330.31,
        damping: 115.42,
    };

    pub const SLOW: Spring = Spring {
        duration: Duration::from_millis(240),
        bounce: 0.12,
        exit: Duration::from_millis(160),
        stiffness: 1269.28,
        damping: 62.7,
    };
}

/// 时间曲线。弹簧的三个参数含义同 [`Spring`]。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curve {
    /// `cubic-bezier()` 控制点 `[x1, y1, x2, y2]`。
    Bezier([f32; 4]),
    Spring { bounce: f32, stiffness: f32, damping: f32 },
}

/// 参照专用时长,只用在 docs/components.md 列出的地方,不是新的速度档。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timing {
    pub duration: Duration,
    pub curve: Curve,
}

#[rustfmt::skip]
impl Timing {
    pub const PRESS_RELEASE: Timing = Timing {
        duration: Duration::from_millis(180),
        curve: Curve::Bezier([0.23, 1.0, 0.32, 1.0]),
    };

    pub const COLOR: Timing = Timing {
        duration: Duration::from_millis(80),
        curve: Curve::Bezier([0.4, 0.0, 0.2, 1.0]),
    };

    pub const RETRACT: Timing = Timing {
        duration: Duration::from_millis(40),
        curve: Curve::Bezier([0.42, 0.0, 1.0, 1.0]),
    };

    pub const SLIDER_PREVIEW: Timing = Timing {
        duration: Duration::from_millis(150),
        curve: Curve::Bezier([0.0, 0.0, 0.58, 1.0]),
    };

    pub const BANNER_OPEN: Timing = Timing {
        duration: Duration::from_millis(320),
        curve: Curve::Spring { bounce: 0.0, stiffness: 832.58, damping: 57.71 },
    };

    pub const BANNER_CLOSE: Timing = Timing {
        duration: Duration::from_millis(240),
        curve: Curve::Bezier([0.42, 0.0, 0.58, 1.0]),
    };

    pub const WORD_IN: Timing = Timing {
        duration: Duration::from_millis(240),
        curve: Curve::Bezier([0.4, 0.0, 0.2, 1.0]),
    };

    pub const WORD_OUT: Timing = Timing {
        duration: Duration::from_millis(160),
        curve: Curve::Bezier([0.4, 0.0, 0.2, 1.0]),
    };

    pub const RECOIL: Timing = Timing {
        duration: Duration::from_millis(420),
        curve: Curve::Spring { bounce: 0.5, stiffness: 916.78, damping: 30.28 },
    };

    pub const LOOP_GLYPH: Timing = Timing {
        duration: Duration::from_millis(6000),
        curve: Curve::Bezier([0.42, 0.0, 0.58, 1.0]),
    };

    pub const LOOP_SHIMMER: Timing = Timing {
        duration: Duration::from_millis(1500),
        curve: Curve::Bezier([0.42, 0.0, 0.58, 1.0]),
    };

    pub const LOOP_PULSE: Timing = Timing {
        duration: Duration::from_millis(2000),
        curve: Curve::Bezier([0.4, 0.0, 0.6, 1.0]),
    };

    pub const LOOP_SPIN: Timing = Timing {
        duration: Duration::from_millis(1000),
        curve: Curve::Bezier([0.65, 0.0, 0.35, 1.0]),
    };
}

/// 退场的 `cubic-bezier()` 控制点 `[x1, y1, x2, y2]`。
pub const EASE_EXIT: [f32; 4] = [0.0, 0.0, 0.58, 1.0];

/// 字体栈,靠前的优先。
#[rustfmt::skip]
pub const FONT_SANS: &[&str] = &["Inter", "system-ui", "sans-serif"];
#[rustfmt::skip]
pub const FONT_MONO: &[&str] = &["ui-monospace", "SFMono-Regular", "Menlo", "Monaco", "Consolas", "Liberation Mono", "Courier New", "monospace"];

/// 跨组件浮层的层级。
pub const Z_STICKY: i32 = 30;
pub const Z_OVERLAY: i32 = 40;
pub const Z_MODAL: i32 = 50;
pub const Z_POPOVER: i32 = 60;
pub const Z_TOOLTIP: i32 = 70;
