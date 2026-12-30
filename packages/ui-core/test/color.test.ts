import { describe, expect, test } from "bun:test";
import {
  colorChannels,
  formatColor,
  formatHex,
  formatOklch,
  limitChannel,
  parseColor,
  parseHsva,
  rgb255,
  setChannel,
  type ColorFormat,
  type HSVA,
} from "../src/components/color.ts";
import { changeColor, createColorModel, syncColorModel } from "../src/components/color-picker.ts";

const hsva = (input: string, keepHue = 0): HSVA => parseHsva(input, keepHue) as HSVA;
const formats: ColorFormat[] = ["hex", "rgb", "hsl", "oklch"];
const samples = ["#6b97ff", "#000000", "#ffffff", "#808080", "#ff3b30", "#123456", "#0f9d58", "#f0e68c"];

describe("格式往返", () => {
  // HSL 输出是整数百分比,OKLCH 保留有限小数位,允许相应的舍入误差。
  const tolerance: Record<ColorFormat, number> = { hex: 0, rgb: 0, hsl: 3, oklch: 1 };

  for (const format of formats) {
    test(format, () => {
      for (const sample of samples) {
        const before = rgb255(hsva(sample));
        const after = rgb255(hsva(formatColor(hsva(sample), format)));
        for (const channel of ["r", "g", "b"] as const) {
          expect(Math.abs(after[channel] - before[channel])).toBeLessThanOrEqual(tolerance[format]);
        }
      }
    });
  }

  test("透明度随每种格式保留", () => {
    for (const format of formats) {
      expect(hsva(formatColor(hsva("#ff000080"), format)).a).toBeCloseTo(128 / 255, 2);
    }
  });
});

describe("色相未定义时不漂移", () => {
  for (const gray of ["#000000", "#808080", "#ffffff"]) {
    test(gray, () => {
      for (const format of formats) {
        let color = hsva(gray, 210);
        for (let round = 0; round < 5; round++) color = hsva(formatColor(color, format), color.h);
        expect(color.h).toBe(210);
        expect(formatHex(color)).toBe(gray);
      }
    });
  }

  test("灰阶的 OKLCH 不带随机色相", () => {
    expect(formatOklch(hsva("#808080"))).toEndWith(" 0.000 0.0)");
  });

  test("把饱和度拖到 0 再拖回来,色相还在", () => {
    const [, saturation] = colorChannels.hsl;
    const start = { color: hsva("#0f9d58"), okHue: undefined };
    const gray = setChannel(start, saturation!, 0);
    expect(gray.color.h).toBeCloseTo(start.color.h, 0);
  });

  test("受控值回传自己发出的字符串时不重新解析", () => {
    const model = createColorModel("#336699");
    const changed = changeColor(model, { color: { h: 123, s: 0, v: 0.5, a: 1 }, okHue: undefined }, "hex");
    expect(syncColorModel(changed.model, changed.value).color.h).toBe(123);
    // 外部换成另一个灰色:沿用当前色相。
    expect(syncColorModel(changed.model, "#ffffff").color.h).toBe(123);
  });
});

describe("解析", () => {
  test("接受的写法", () => {
    expect(rgb255(hsva("f00"))).toEqual({ r: 255, g: 0, b: 0 });
    expect(rgb255(hsva("rgb(100% 0% 0% / 50%)"))).toEqual({ r: 255, g: 0, b: 0 });
    expect(rgb255(hsva("hsl(480deg, 100%, 50%)"))).toEqual({ r: 0, g: 255, b: 0 });
    expect(hsva("rgba(0,0,0,0.5)").a).toBe(0.5);
  });

  test("无效输入返回 null", () => {
    for (const input of ["", "#12", "#12345", "#ggg", "red", "rgb(1,2)", "rgb(a,b,c)", "hsl()", "lab(1 2 3)"]) {
      expect(parseColor(input)).toBeNull();
    }
    expect(parseHsva(null)).toBeNull();
  });

  test("解析不了的受控值保留当前颜色", () => {
    const model = createColorModel("#336699");
    expect(syncColorModel(model, "not a color").color).toEqual(model.color);
  });

  test("通道超限:色相回绕,其余夹紧", () => {
    const [hue, saturation] = colorChannels.hsl;
    expect(limitChannel(361, hue!)).toBe(1);
    expect(limitChannel(-1, hue!)).toBe(359);
    expect(limitChannel(360, hue!)).toBe(360);
    expect(limitChannel(140, saturation!)).toBe(100);
  });
});
