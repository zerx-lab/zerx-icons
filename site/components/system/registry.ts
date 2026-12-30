// System 页的登记表:新增一页就在同目录写数据模块,再加进这里。
import { fluidHover } from "./fluid-hover.ts";
import { motion } from "./motion.ts";
import { reveal } from "./reveal.ts";
import { scrollbars } from "./scrollbars.ts";
import { sizes } from "./sizes.ts";
import { surfaces } from "./surfaces.ts";
import type { SystemPage } from "./types.ts";
import { typography } from "./typography.ts";

export const SYSTEM_PAGES: readonly SystemPage[] = [motion, fluidHover, surfaces, sizes, typography, scrollbars, reveal];
