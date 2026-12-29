---
description: "阻止为了让图标通过检查而改动设计阈值"
scope:
  - "tool:edit(compiler/design.ts)"
  - "tool:write(compiler/design.ts)"
  - "tool:edit(**/compiler/design.ts)"
  - "tool:write(**/compiler/design.ts)"
interruptMode: always
repeatMode: after-gap
condition: "const (MARGIN|LONG_SIDE|SQUARE_SIDE|EDGE|TOLERANCE|MASS_WEIGHT|MIN_[A-Z_]+|MAX_[A-Z_]+)\\s*="
---

正在改动 `compiler/design.ts` 的设计阈值。阈值是全部图标共用的标准。

- **为了让某个图标通过检查**:停下,改图形。
- **用户明确要求调整规则**:可以继续,但同时更新 `docs/icon-design.md` 里的数值与理由,并用全部图标跑 `bun run check`。
- **你认为阈值不合理**:先说明理由和受影响的图标,征得用户同意再改。
- **只是重构,数值没变**:可以继续。
