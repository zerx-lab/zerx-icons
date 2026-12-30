import { Text, View } from "nsh";
import { TableOfContents, TableOfContentsAnchor, TableOfContentsScroll } from "zerx-ui-nsh";

const headings = [
  [2, "toc-headings-install", "Installation"],
  [3, "toc-headings-packages", "Package managers"],
  [3, "toc-headings-manual", "Manual setup"],
  [2, "toc-headings-theming", "Theming"],
  [3, "toc-headings-tokens", "Color tokens"],
  [3, "toc-headings-dark", "Following the system color scheme and overriding it per region"],
  [2, "toc-headings-upgrading", "Upgrading"],
] as const;

// 原生目标没有 DOM,条目由同一份标题数据给出(h2 是 1 级,h3 是 2 级)。
const items = headings.map(([tag, id, label]) => ({ id, label, level: tag - 1 }));

export default function Headings() {
  return (
    <View class="relative w-full h-[380px]">
      <TableOfContentsScroll focusable={false}>
        <View class="pr-[72px] pl-6">
          {headings.map(([tag, id, title]) => (
            <View>
              <TableOfContentsAnchor id={id}>
                <Text class={`pt-6 pb-2 leading-5 font-bold text-foreground ${tag === 2 ? "text-base" : "text-sm"}`}>
                  {title}
                </Text>
              </TableOfContentsAnchor>
              <Text class="text-[13px] leading-5 text-muted-foreground">
                Add the package, import the stylesheet once and render a component. Nothing else needs configuring, and
                every value you might want to change is a CSS variable.
              </Text>
              <Text class="my-[13px] text-[13px] leading-5 text-muted-foreground">
                The defaults are chosen to look right on their own, so start there and adjust only what your product
                actually needs.
              </Text>
            </View>
          ))}
        </View>
      </TableOfContentsScroll>
      <View class="absolute top-0 bottom-0 right-6 justify-center">
        <TableOfContents items={items} side="right" />
      </View>
    </View>
  );
}
