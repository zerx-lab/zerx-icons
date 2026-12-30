import type { ThumbnailFile } from "@zerx-ui/core/file-thumbnail";
import type { ExtractPublicPropTypes, PropType } from "vue";

export const fileThumbnailProps = {
  file: { type: Object as PropType<ThumbnailFile>, required: true as const },
  /** 边长(像素)。 */
  size: Number,
  /** 嵌套场景下指定圆角。 */
  radius: Number,
};

export type FileThumbnailProps = ExtractPublicPropTypes<typeof fileThumbnailProps>;
