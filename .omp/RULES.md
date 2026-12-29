# 图标硬性要求

新增、修改或用脚本生成 `icons/` 下的图形时,主会话和子代理都必须:

- 动手前先读 `rule://icon-design` 与 `docs/icon-design.md`。
- 四种风格一起改,改完运行 `bun run build` 和 `bun run check`。
- 检查不通过就改图形;未经用户同意,不改 `compiler/design.ts` 的阈值,不改 `data-part` 绕过。
