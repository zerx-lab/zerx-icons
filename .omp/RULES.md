# 图标硬性要求

新增、修改或用脚本生成 `icons/` 下的图形时,主会话和子代理都必须:

- 动手前先读 `rule://icon-design` 与 `docs/icon-design.md`。
- 四种风格一起改,改完运行 `bun run build` 和 `bun run check`。
- 隐喻、容器、色系从规范的表里选,动笔前先写明;颜色只取 `compiler/paint.ts` 的色板。
- 检查不通过就改图形;未经用户同意,不改 `compiler/design.ts` 的阈值和 `compiler/paint.ts` 的色板,不改 `data-part` 或写 `multicolor` 绕过。
- 新增风格或动画前先读 `rule://icon-style-motion`。能由编译器算出的风格不手画。
