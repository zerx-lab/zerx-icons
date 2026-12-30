import type { Glyph } from "@zerx-ui/core/glyphs";
import type { ComponentPropsWithRef, ReactNode } from "react";

export type IconProps = ComponentPropsWithRef<"svg"> & { glyph: Glyph };

/** 组件内部画 `Glyph`。尺寸一般由组件样式给,这里的 16 只是兜底。 */
export function Icon({ glyph, strokeWidth = 1.5, ...props }: IconProps): ReactNode {
  return (
    <svg
      width={16}
      height={16}
      {...props}
      viewBox={glyph.viewBox}
      fill="none"
      stroke="currentColor"
      strokeWidth={strokeWidth}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      {glyph.paths.map((path) => (
        <path key={path} d={path} />
      ))}
    </svg>
  );
}
