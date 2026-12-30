/** 每个示例底部的“重放”:换 `key` 重建内容,受控状态一并清空。 */
import { Button } from "@zerx-ui/react";
import { Fragment, createElement, useState, type ReactNode } from "react";

export function Replay({ height, children }: { height: number; children: ReactNode }) {
  const [run, setRun] = useState(0);
  return createElement(
    "div",
    { style: { display: "flex", flexDirection: "column", gap: 12, width: "100%", maxWidth: 520, minHeight: height } },
    createElement(Fragment, { key: run }, children),
    createElement(
      "div",
      { style: { marginTop: "auto" } },
      createElement(Button, { variant: "ghost", size: "compact", onClick: () => setRun(run + 1) }, "Replay"),
    ),
  );
}
