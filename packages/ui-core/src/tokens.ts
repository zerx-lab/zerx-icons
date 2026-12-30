// 由 compiler/emit/tokens.ts 根据 tokens/tokens.json 生成,不要手改。

/** 单位是秒;`duration` + `bounce` 按 `motion` 库的定义,在 `duration` 时停稳。 */
export const spring = {
  "fast": {
    "duration": 0.08,
    "bounce": 0,
    "exit": 0.06
  },
  "moderate": {
    "duration": 0.16,
    "bounce": 0,
    "exit": 0.12
  },
  "slow": {
    "duration": 0.24,
    "bounce": 0.12,
    "exit": 0.16
  }
} as const;

/** 退场的 `cubic-bezier()` 控制点。 */
export const easeExit = [
  0,
  0,
  0.58,
  1
] as const;

export const accent = "#6B97FF" as const;

/** CSS `font-family` 的值。 */
export const font = {
  "sans": "\"Inter\", system-ui, sans-serif",
  "mono": "ui-monospace, \"SFMono-Regular\", \"Menlo\", \"Monaco\", \"Consolas\", \"Liberation Mono\", \"Courier New\", monospace"
} as const;

export const size = {
  "default": {
    "control": 36,
    "icon": 16,
    "padControl": 12,
    "padRow": 8,
    "gap": 8,
    "segmentItem": 28,
    "segmentPad": 4,
    "touchField": 16
  },
  "compact": {
    "control": 28,
    "icon": 14,
    "padControl": 10,
    "padRow": 6,
    "gap": 4,
    "segmentItem": 24,
    "segmentPad": 2,
    "touchField": 16
  }
} as const;

export const radius = {
  "sharp": {
    "item": 1,
    "control": 1,
    "container": 1,
    "focus": 3,
    "merged": 1,
    "key": 2
  },
  "rounded": {
    "item": 8,
    "control": 8,
    "container": 12,
    "focus": 10,
    "merged": 8,
    "key": 2
  },
  "pill": {
    "item": 20,
    "control": 20,
    "container": 24,
    "focus": 22,
    "merged": 16,
    "key": 2
  }
} as const;

export const typeScale = {
  "default": {
    "display": {
      "size": 28,
      "lineHeight": 34
    },
    "title": {
      "size": 16,
      "lineHeight": 22
    },
    "subtitle": {
      "size": 14,
      "lineHeight": 20
    },
    "body": {
      "size": 13,
      "lineHeight": 20
    },
    "caption": {
      "size": 12,
      "lineHeight": 16
    },
    "micro": {
      "size": 11,
      "lineHeight": 14
    }
  },
  "compact": {
    "display": {
      "size": 24,
      "lineHeight": 30
    },
    "title": {
      "size": 15,
      "lineHeight": 20
    },
    "subtitle": {
      "size": 13,
      "lineHeight": 18
    },
    "body": {
      "size": 12,
      "lineHeight": 18
    },
    "caption": {
      "size": 11,
      "lineHeight": 14
    },
    "micro": {
      "size": 10,
      "lineHeight": 12
    }
  }
} as const;

export const fontWeight = {
  "normal": {
    "wght": 400,
    "opsz": 14
  },
  "semibold": {
    "wght": 550,
    "opsz": 18
  },
  "bold": {
    "wght": 700,
    "opsz": 25
  }
} as const;

export const z = {
  "sticky": 30,
  "overlay": 40,
  "modal": 50,
  "popover": 60,
  "tooltip": 70
} as const;

/** 参照专用时长,只用在 docs/components.md 列出的地方。单位是秒;有 `bounce` 的是弹簧,定义同 `spring`。 */
export const timings = {
  "pressRelease": {
    "duration": 0.18,
    "curve": [
      0.23,
      1,
      0.32,
      1
    ]
  },
  "color": {
    "duration": 0.08,
    "curve": [
      0.4,
      0,
      0.2,
      1
    ]
  },
  "retract": {
    "duration": 0.04,
    "curve": [
      0.42,
      0,
      1,
      1
    ]
  },
  "sliderPreview": {
    "duration": 0.15,
    "curve": [
      0,
      0,
      0.58,
      1
    ]
  },
  "bannerOpen": {
    "duration": 0.32,
    "bounce": 0
  },
  "bannerClose": {
    "duration": 0.24,
    "curve": [
      0.42,
      0,
      0.58,
      1
    ]
  },
  "wordIn": {
    "duration": 0.24,
    "curve": [
      0.4,
      0,
      0.2,
      1
    ]
  },
  "wordOut": {
    "duration": 0.16,
    "curve": [
      0.4,
      0,
      0.2,
      1
    ]
  },
  "recoil": {
    "duration": 0.42,
    "bounce": 0.5
  },
  "loopGlyph": {
    "duration": 6,
    "curve": [
      0.42,
      0,
      0.58,
      1
    ]
  },
  "loopShimmer": {
    "duration": 1.5,
    "curve": [
      0.42,
      0,
      0.58,
      1
    ]
  },
  "loopPulse": {
    "duration": 2,
    "curve": [
      0.4,
      0,
      0.6,
      1
    ]
  },
  "loopSpin": {
    "duration": 1,
    "curve": [
      0.65,
      0,
      0.35,
      1
    ]
  }
} as const;

export type Tier = keyof typeof spring;
export type SizeName = keyof typeof size;
export type RadiusName = keyof typeof radius;
export type TypeRoleName = keyof typeof typeScale.default;
export type TimingName = keyof typeof timings;
