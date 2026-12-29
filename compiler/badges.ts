// 状态徽标:叠在图标右下角的小圆片。图形是以 (17.5, 17.5) 为中心的一条填充轮廓,单色时从圆片里镂空。
import { z } from "zod";
import source from "../badges.json" with { type: "json" };
import { PALETTE, STEPS } from "./paint.ts";

const Source = z.record(
  z.string().regex(/^[a-z]+(-[a-z]+)*$/),
  z.strictObject({
    title: z.strictObject({ zh: z.string().min(1), en: z.string().min(1) }),
    hue: z.enum(Object.keys(PALETTE) as (keyof typeof PALETTE)[]),
    d: z.string().min(1),
  }),
);

export const BADGES = Object.entries(Source.parse(source)).map(([name, { title, hue, d }]) => ({
  name,
  title,
  d,
  color: PALETTE[hue][STEPS.indexOf(600)] ?? "",
}));
