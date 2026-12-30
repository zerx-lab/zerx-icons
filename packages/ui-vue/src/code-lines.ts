/** `<pre>` 里的空白会原样显示,行与 token 用渲染函数写,不用模板。CodeBlock 内部使用。 */
import type { CodeBlockLines, CodeToken } from "@zerx-ui/core/code-block";
import { h, type FunctionalComponent, type PropType, type VNodeChild } from "vue";

function tokens(line: readonly CodeToken[]): VNodeChild[] {
  return line.map(({ type, text }) => (type === "plain" ? text : h("span", { "data-token": type }, text)));
}

export const CodeLines: FunctionalComponent<{ lines: CodeBlockLines; lineNumbers: boolean }> = (props) =>
  h("pre", { "data-part": "pre" }, [
    h(
      "code",
      { "data-part": "code" },
      props.lineNumbers
        ? props.lines.rows.map((line, index) =>
            h("span", { key: index, "data-part": "line" }, [
              h("span", { "data-part": "number", "aria-hidden": "true", style: { width: `${props.lines.digits}ch` } }, index + 1),
              h("span", { "data-part": "text" }, tokens(line)),
            ]),
          )
        : tokens(props.lines.rows[0] ?? []),
    ),
  ]);
CodeLines.props = {
  lines: { type: Object as PropType<CodeBlockLines>, required: true },
  lineNumbers: { type: Boolean, required: true },
};
