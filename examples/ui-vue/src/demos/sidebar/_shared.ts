/** 侧栏示例共用的预览框、图标与组合部件。 */
import { chevronDown, chevronsUpDown, close, plus, search, type Glyph } from "@zerx-ui/core/glyphs";
import { SIDEBAR_POPUP, sidebarCalloutsBehavior, sidebarPart } from "@zerx-ui/core/sidebar";
import {
  DropdownContent,
  DropdownMenu,
  DropdownSeparator,
  DropdownTrigger,
  KbdGroup,
  MenuItem,
  SidebarGroupAction,
  SidebarInput,
  SidebarInset,
  SidebarMenu,
  SidebarMenuButton,
  SidebarMenuItem,
  SidebarProvider,
  SidebarTrigger,
} from "@zerx-ui/vue";
import { useBehavior } from "@zerx-ui/vue/adapter";
import Icon from "@zerx-ui/vue/Icon.vue";
import { defineComponent, h, mergeProps, onWatcherCleanup, ref, shallowRef, watch, type PropType } from "vue";

const glyph = (...paths: string[]): Glyph => ({ viewBox: "0 0 24 24", paths });

export const glyphs = {
  home: glyph("M4 11l8-7 8 7", "M6 10v10h12V10"),
  inbox: glyph("M4 13l3-8h10l3 8v6H4z", "M4 13h5l1.5 2.5h3L15 13h5"),
  calendar: glyph("M5 6h14v14H5z", "M5 10h14", "M9 4v4", "M15 4v4"),
  chart: glyph("M6 20v-8", "M12 20V5", "M18 20v-6"),
  folder: glyph("M4 6h5l2 2h9v11H4z"),
  book: glyph("M5 5h5a2 2 0 0 1 2 2v12a2 2 0 0 0-2-2H5z", "M19 5h-5a2 2 0 0 0-2 2v12a2 2 0 0 1 2-2h5z"),
  users: glyph("M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7z", "M3 20c0-3.5 2.5-5.5 6-5.5s6 2 6 5.5", "M16 5a3 3 0 0 1 0 6", "M18 15c2 .8 3 2.5 3 5"),
  card: glyph("M4 6h16v12H4z", "M4 10h16"),
  star: glyph("M12 4l2.4 5 5.6.8-4 3.9 1 5.5-5-2.7-5 2.7 1-5.5-4-3.9 5.6-.8z"),
};

/** 预览框:高度固定,永远按桌面布局,不写 cookie,也就不会贴到页面上。 */
export const Frame = defineComponent({
  inheritAttrs: false,
  props: { height: { type: Number, default: 560 } },
  setup(props, { attrs, slots }) {
    return () =>
      h(
        SidebarProvider,
        mergeProps(
          {
            mobileBreakpoint: 0,
            persist: false,
            style: { "--sidebar-height": `${props.height}px`, height: `${props.height}px`, overflow: "hidden" },
          },
          attrs,
        ),
        { default: slots.default },
      );
  },
});

/** 主区:顶栏里的开关按钮加几块占位内容。 */
export const Page = defineComponent({
  props: { title: { type: String, required: true }, note: String },
  setup(props) {
    return () =>
      h(SidebarInset, null, {
        default: () => [
          h("div", { ...sidebarPart("topbar") }, [h(SidebarTrigger), h("span", props.title)]),
          h("div", { style: { display: "grid", gap: "12px", padding: "8px 16px 16px" } }, [
            props.note ? h("p", { style: { margin: 0, color: "var(--zx-muted-foreground)" } }, props.note) : null,
            ...[88, 160, 120].map((height) =>
              h("div", {
                key: height,
                style: { height: `${height}px`, borderRadius: "var(--zx-radius-container)", background: "var(--zx-hover)" },
              }),
            ),
          ]),
        ],
      });
  },
});

const workspaces = ["Northwind", "Fabrikam", "Contoso"];

export const Workspace = defineComponent({
  setup() {
    const name = ref("Northwind");
    return () =>
      h("div", { "data-part": "workspace" }, [
        h(SidebarMenu, null, {
          default: () =>
            h(SidebarMenuItem, null, {
              default: () =>
                h(DropdownMenu, null, {
                  default: () => [
                    h(DropdownTrigger, null, {
                      default: () =>
                        h(SidebarMenuButton, null, {
                          default: () => [
                            name.value,
                            h("span", { "data-part": "workspace-chevron", "aria-hidden": "true" }, [
                              h(Icon, { glyph: chevronDown }),
                            ]),
                          ],
                        }),
                    }),
                    h(
                      DropdownContent,
                      { class: SIDEBAR_POPUP },
                      {
                        default: () => [
                          ...workspaces.map((item) =>
                            h(MenuItem, {
                              key: item,
                              value: item,
                              label: item,
                              checked: item === name.value,
                              onSelect: () => (name.value = item),
                            }),
                          ),
                          h(DropdownSeparator),
                          h(MenuItem, { value: "new", label: "New workspace" }),
                        ],
                      },
                    ),
                  ],
                }),
            }),
        }),
        h("span", { "data-part": "workspace-mark", "aria-hidden": "true" }, name.value.charAt(0)),
        h("span", { "data-part": "workspace-trigger" }, [h(SidebarTrigger, { size: "icon-compact" })]),
      ]);
  },
});

export const UserRow = defineComponent({
  setup() {
    const button = () =>
      h(SidebarMenuButton, null, {
        icon: () =>
          h("span", { "data-part": "avatar", style: { display: "grid", placeItems: "center", fontSize: "9px" } }, "AL"),
        default: () => [
          "Ada Lovelace",
          h("span", { "data-part": "row-chevron", "aria-hidden": "true" }, [h(Icon, { glyph: chevronsUpDown })]),
        ],
      });
    const content = () =>
      h(
        DropdownContent,
        { class: SIDEBAR_POPUP, side: "top", sideOffset: 6 },
        {
          default: () => [
            h(MenuItem, { value: "account", label: "Account" }),
            h(MenuItem, { value: "billing", label: "Billing" }),
            h(MenuItem, { value: "notifications", label: "Notifications" }),
            h(DropdownSeparator),
            h(MenuItem, { value: "signout", label: "Sign out" }),
          ],
        },
      );
    return () =>
      h(SidebarMenu, null, {
        default: () =>
          h(SidebarMenuItem, null, {
            default: () =>
              h(DropdownMenu, null, { default: () => [h(DropdownTrigger, null, { default: button }), content()] }),
          }),
      });
  },
});

export const Search = defineComponent({
  setup: () => () =>
    h("div", { "data-part": "search" }, [
      h(Icon, { glyph: search }),
      h(SidebarInput, { placeholder: "Search", "aria-label": "Search" }),
      h(KbdGroup, { keys: "mod+k", "data-part": "search-keys" }),
    ]),
});

export const IconAction = defineComponent({
  props: { label: { type: String, required: true }, glyph: { type: Object as PropType<Glyph>, required: true } },
  setup(props) {
    return () => h(SidebarGroupAction, { label: props.label }, { default: () => h(Icon, { glyph: props.glyph }) });
  },
});

export const NewAction = defineComponent({
  setup: () => () => h(IconAction, { label: "New page", glyph: plus }),
});

interface Callout {
  id: string;
  title: string;
  body: string;
}

const callouts: Callout[] = [
  { id: "trial", title: "Trial ends Friday", body: "Add a card to keep your history." },
  { id: "invite", title: "Invite your team", body: "Three seats are still free." },
  { id: "update", title: "Version 4 is out", body: "Faster search and saved views." },
];

/** 提示卡堆叠;全部关掉后过一会儿补回来。 */
export const Callouts = defineComponent({
  props: { banner: Boolean },
  setup(props) {
    const items = shallowRef(callouts);
    watch(items, (list) => {
      if (list.length > 0) return;
      const timer = setTimeout(() => (items.value = callouts), 1600);
      onWatcherCleanup(() => clearTimeout(timer));
    });
    const onDismiss = (id: string): void => {
      items.value = items.value.filter((item) => item.id !== id);
    };
    const stack = useBehavior(sidebarCalloutsBehavior, () => ({ expandable: !props.banner, onDismiss }));

    return () =>
      h(
        "div",
        { ...sidebarPart("callouts"), ref: stack.ref },
        items.value.map((item) =>
          h("div", { key: item.id, "data-part": "callout", "data-value": item.id }, [
            props.banner
              ? h("div", {
                  "aria-hidden": "true",
                  style: {
                    height: "72px",
                    background:
                      "linear-gradient(135deg, var(--zx-accent), color-mix(in oklab, var(--zx-accent) 20%, transparent))",
                  },
                })
              : null,
            h("div", { style: { padding: "8px 36px 8px 12px" } }, [
              h(
                "div",
                { style: { fontVariationSettings: '"opsz" var(--zx-opsz-semibold)', fontWeight: "var(--zx-fw-semibold)" } },
                item.title,
              ),
              h(
                "div",
                {
                  style: {
                    color: "var(--zx-muted-foreground)",
                    fontSize: "var(--zx-fs-caption)",
                    lineHeight: "var(--zx-lh-caption)",
                  },
                },
                item.body,
              ),
            ]),
            h("span", { "data-part": "callout-close", style: { position: "absolute", top: "6px", right: "6px" } }, [
              h(IconAction, { label: `Dismiss ${item.title}`, glyph: close }),
            ]),
          ]),
        ),
      );
  },
});
