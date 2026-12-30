import type { CodeBlockOptions } from "@zerx-ui/core/code-block";
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

export { default as CodeBlock } from "./CodeBlock.svelte";
export type { CodeBlockSize } from "@zerx-ui/core/code-block";

export type CodeBlockProps = Omit<HTMLAttributes<HTMLDivElement>, "title" | "children"> &
  CodeBlockOptions & {
    title?: string | Snippet;
    /** 有它就不用内置上色,直接渲染它。 */
    children?: Snippet;
    onCopy?: () => void;
    ref?: HTMLDivElement | null;
  };
