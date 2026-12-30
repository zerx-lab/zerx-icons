/**
 * FileThumbnail 的框架无关部分,InputMessage 与 ChatMessage 共用。样式在 `styles/file-thumbnail.css`,
 * 手感记录见 `components/input-message/craft.md` 的 A5。
 *
 * ```
 * <div {...fileThumbnailAttrs({ file })} style={fileThumbnailStyle({ size, radius })}>   ← fileThumbnailBehavior
 *   fileThumbnailKind(file) === "image":
 *     <img data-part="image" alt={fileThumbnailName(file)} draggable="false" />          src 归行为写
 *     <span data-part="spinner" role="status" aria-label="Loading preview" />
 *   <span data-part="fallback" role="img" aria-label={fileThumbnailName(file)}>glyphs.file</span>
 * </div>
 * ```
 * 根的 `data-state`(`loading` / `ready` / `error`)归行为写,样式据此决定显示哪一部分。
 */
import type { Attrs } from "../attrs";
import type { Behavior } from "../behavior";

export interface RemoteFile {
  url: string;
  mediaType: string;
  filename?: string | undefined;
}

export type ThumbnailFile = File | RemoteFile;

export function fileThumbnailName(file: ThumbnailFile): string {
  return "url" in file ? (file.filename ?? "Attachment") : file.name;
}

/** 本地文件与远程文件里只有图片有缩略图,其余画文档图标。 */
export function fileThumbnailKind(file: ThumbnailFile): "image" | "file" {
  return ("url" in file ? file.mediaType : file.type).startsWith("image/") ? "image" : "file";
}

export function fileThumbnailAttrs({ file }: { file: ThumbnailFile }): Attrs {
  return { class: "zx-file-thumbnail", "data-kind": fileThumbnailKind(file) };
}

/** 写到根元素 `style` 上的变量。 */
export function fileThumbnailStyle({ size, radius }: { size?: number | undefined; radius?: number | undefined }): Record<string, string> {
  const style: Record<string, string> = {};
  if (size !== undefined) style["--zx-thumb-size"] = `${size}px`;
  if (radius !== undefined) style["--zx-thumb-radius"] = `${radius}px`;
  return style;
}

/* 同一文件的 object URL 按引用计数,最后一个使用者卸载时撤销。 */
const urls = new Map<File, { url: string; count: number }>();

function acquire(file: File): string {
  let entry = urls.get(file);
  if (!entry) urls.set(file, (entry = { url: URL.createObjectURL(file), count: 0 }));
  entry.count++;
  return entry.url;
}

function release(file: File): void {
  const entry = urls.get(file);
  if (!entry || --entry.count > 0) return;
  URL.revokeObjectURL(entry.url);
  urls.delete(file);
}

export interface FileThumbnailBehaviorOptions {
  file: ThumbnailFile;
}

export function fileThumbnailBehavior(
  root: HTMLElement,
  initial: FileThumbnailBehaviorOptions,
): Behavior<FileThumbnailBehaviorOptions> {
  let file = initial.file;
  let held: File | null = null;
  let source = "";
  const events = new AbortController();

  function load(): void {
    const image = root.querySelector<HTMLImageElement>(':scope > [data-part="image"]');
    const previous = held;
    held = null;
    if (!image) {
      root.setAttribute("data-state", "error");
    } else {
      if (!("url" in file)) held = file;
      const next = "url" in file ? file.url : acquire(file);
      if (next !== source) {
        source = next;
        root.setAttribute("data-state", "loading");
        image.src = next;
      }
    }
    if (previous) release(previous);
  }

  // `load` / `error` 不冒泡,用捕获。
  const settle = (state: string) => () => root.setAttribute("data-state", state);
  root.addEventListener("load", settle("ready"), { capture: true, signal: events.signal });
  root.addEventListener("error", settle("error"), { capture: true, signal: events.signal });
  load();

  return {
    update(next) {
      if (next.file === file) return;
      file = next.file;
      load();
    },
    destroy() {
      events.abort();
      if (held) release(held);
    },
  };
}
