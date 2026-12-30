// 由上游字体生成本目录的静态子集。
// 用法:bun fonts/generate.ts <InterVariable.ttf> <JetBrainsMono-Regular.ttf>
//
// gpui 的文字系统只取可变字体的默认实例,所以每个字重单独切出静态字体。
import { $ } from "bun";
import { join } from "node:path";

const [inter, mono] = process.argv.slice(2);
if (!inter || !mono) throw new Error("usage: bun fonts/generate.ts <InterVariable.ttf> <JetBrainsMono-Regular.ttf>");

const script = `
import sys
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables._n_a_m_e import makeName
from fontTools.varLib.instancer import instantiateVariableFont
from fontTools import subset

inter, mono, out = sys.argv[1:]

ranges = [
    (0x0020, 0x007E), (0x00A0, 0x017F), (0x02BB, 0x02BC), (0x02C6, 0x02DC),
    (0x2000, 0x206F), (0x20A0, 0x20C0), (0x2122, 0x2122), (0x2190, 0x21FF),
    (0x2200, 0x22FF), (0x2300, 0x23FF), (0x2500, 0x25FF), (0x2713, 0x2718),
    (0xFFFD, 0xFFFD),
]
unicodes = [c for lo, hi in ranges for c in range(lo, hi + 1)]

def trim(font):
    options = subset.Options()
    options.hinting = False
    options.layout_features = ["kern", "liga", "calt", "ccmp", "locl", "mark", "mkmk", "tnum", "case", "frac"]
    options.name_IDs = [0, 1, 2, 3, 4, 6, 13, 14]
    options.notdef_outline = True
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=unicodes)
    subsetter.subset(font)

def rename(font, family, style):
    name = font["name"]
    name.names = [r for r in name.names if r.nameID not in (1, 2, 3, 4, 6, 16, 17, 21, 22, 25)]
    postscript = family.replace(" ", "") + "-" + style
    for name_id, value in ((1, family), (2, style), (3, postscript), (4, family + " " + style), (6, postscript)):
        name.names.append(makeName(value, name_id, 3, 1, 0x409))

# (样式名, wght, opsz, usWeightClass)。550 的字形记作 600:macOS 按 CSS 规则匹配,
# 请求 550 时只向更粗的字重找,记作 550 会因 CoreText 换算的误差落到 700 上。
for style, wght, opsz, weight_class in (("Regular", 400, 14, 400), ("SemiBold", 550, 18, 600), ("Bold", 700, 25, 700)):
    font = instantiateVariableFont(TTFont(inter), {"wght": wght, "opsz": opsz})
    trim(font)
    rename(font, "Zx Inter", style)
    font["OS/2"].usWeightClass = weight_class
    if style == "Regular":
        # gpui 的 web 文字系统把默认字体 .SystemUIFont 解析成 "IBM Plex Sans",找不到任何后备时会 panic;
        # 布局外量文字(如输入框在首帧前设值)用的就是默认字体,所以给常规体加一个同名别名。
        font["name"].names.append(makeName("IBM Plex Sans", 1, 3, 1, 0x809))
    font.save(out + "/ZxInter-" + style + ".ttf")

font = TTFont(mono)
trim(font)
rename(font, "Zx Mono", "Regular")
font.save(out + "/ZxMono-Regular.ttf")
`;

const out = import.meta.dir;
await $`uv run --no-project --with fonttools==4.60.2 python -c ${script} ${inter} ${mono} ${join(out)}`;
