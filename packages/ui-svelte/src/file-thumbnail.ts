import type { ThumbnailFile } from "@zerx-ui/core/file-thumbnail";
import type { HTMLAttributes } from "svelte/elements";

export { default as FileThumbnail } from "./FileThumbnail.svelte";
export type { RemoteFile, ThumbnailFile } from "@zerx-ui/core/file-thumbnail";

export type FileThumbnailProps = Omit<HTMLAttributes<HTMLDivElement>, "children"> & {
  file: ThumbnailFile;
  size?: number;
  radius?: number;
  ref?: HTMLDivElement | null;
};
