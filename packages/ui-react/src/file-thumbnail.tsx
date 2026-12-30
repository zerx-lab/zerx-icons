import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/file-thumbnail.css";
import { cx } from "@zerx-ui/core/attrs";
import {
  fileThumbnailAttrs,
  fileThumbnailBehavior,
  fileThumbnailKind,
  fileThumbnailName,
  fileThumbnailStyle,
  type ThumbnailFile,
} from "@zerx-ui/core/file-thumbnail";
import { file as fileGlyph } from "@zerx-ui/core/glyphs";
import type { ComponentPropsWithRef, CSSProperties, ReactNode } from "react";
import { reactProps, useBehavior, useMergedRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";

export type { RemoteFile, ThumbnailFile } from "@zerx-ui/core/file-thumbnail";

export interface FileThumbnailProps extends ComponentPropsWithRef<"div"> {
  file: ThumbnailFile;
  size?: number;
  radius?: number;
}

export function FileThumbnail({ file, size, radius, className, style, ref, ...props }: FileThumbnailProps): ReactNode {
  const [behaviorRef] = useBehavior(fileThumbnailBehavior, { file });
  const rootRef = useMergedRefs<HTMLDivElement>(behaviorRef, ref);
  const attrs = reactProps(fileThumbnailAttrs({ file }));
  const name = fileThumbnailName(file);
  return (
    <div
      {...props}
      {...attrs}
      className={cx(attrs.className, className)}
      style={{ ...(fileThumbnailStyle({ size, radius }) as CSSProperties), ...style }}
      ref={rootRef}
    >
      {fileThumbnailKind(file) === "image" && (
        <>
          <img data-part="image" alt={name} draggable={false} />
          <span data-part="spinner" role="status" aria-label="Loading preview" />
        </>
      )}
      <span data-part="fallback" role="img" aria-label={name}>
        <Icon glyph={fileGlyph} />
      </span>
    </div>
  );
}
