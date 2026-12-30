import { cx } from "@zerx-ui/core/attrs";
import {
  fileThumbnailAttrs,
  fileThumbnailBehavior,
  fileThumbnailKind,
  fileThumbnailName,
  fileThumbnailStyle,
  type RemoteFile,
  type ThumbnailFile,
} from "@zerx-ui/core/file-thumbnail";
import { file as fileGlyph } from "@zerx-ui/core/glyphs";
import { Show, splitProps, type JSX } from "solid-js";
import { createBehavior, domAttrs, mergeRefs } from "./adapter.ts";
import { Icon } from "./icon.tsx";
import "@zerx-ui/core/styles/base.css";
import "@zerx-ui/core/styles/file-thumbnail.css";

export type { RemoteFile, ThumbnailFile };

export type FileThumbnailProps = Omit<JSX.HTMLAttributes<HTMLDivElement>, "style"> & {
  file: ThumbnailFile;
  size?: number;
  radius?: number;
  style?: JSX.CSSProperties;
};

export function FileThumbnail(props: FileThumbnailProps): JSX.Element {
  const [local, rest] = splitProps(props, ["file", "size", "radius", "class", "style", "ref"]);
  const behavior = createBehavior(fileThumbnailBehavior, () => ({ file: local.file }));
  const name = () => fileThumbnailName(local.file);
  return (
    <div
      {...rest}
      {...domAttrs(fileThumbnailAttrs({ file: local.file }))}
      class={cx("zx-file-thumbnail", local.class)}
      style={{ ...fileThumbnailStyle({ size: local.size, radius: local.radius }), ...local.style }}
      ref={mergeRefs(behavior.ref, local.ref)}
    >
      <Show when={fileThumbnailKind(local.file) === "image"}>
        <img data-part="image" alt={name()} draggable="false" />
        <span data-part="spinner" role="status" aria-label="Loading preview" />
      </Show>
      <span data-part="fallback" role="img" aria-label={name()}>
        <Icon glyph={fileGlyph} />
      </span>
    </div>
  );
}
