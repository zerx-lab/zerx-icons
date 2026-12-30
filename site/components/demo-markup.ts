// System 页现场演示的静态结构。只在生成页面时用,交互在 demo-behavior.ts。
import { typeScale, type TypeRoleName } from "../../packages/ui-core/src/tokens.ts";
import { message } from "./html.ts";
import type { DemoBlock } from "./system/types.ts";

const each = <T>(items: readonly T[], render: (item: T, index: number) => string) => items.map(render).join("");
const range = (length: number) => Array.from({ length }, (_, index) => index + 1);

const ROWS = ["Profile", "Notifications", "Appearance", "Billing"];
const CARDS = ["Inbox", "Drafts", "Sent", "Archive", "Spam", "Trash"];
const MENU = ["Rename", "Duplicate", "Delete"];

const hover = () => `<div class="demo hover-demo" lang="en">
<ul class="demo-list" data-glide="button">${each(ROWS, (name) => `<li><button type="button">${name}</button></li>`)}</ul>
<div class="demo-grid" data-glide="button" data-nearest>${each(CARDS, (name) => `<button type="button">${name}</button>`)}</div>
<p class="demo-status" role="status">Nothing clicked yet.</p>
</div>`;

const reveal = () => `<div class="demo reveal-demo" lang="en">
<button type="button" class="button" data-replay>Replay</button>
<div class="reveal-stages">
<figure><figcaption><code>zx-reveal-product</code></figcaption><div class="zx-reveal-product"><p>Revenue</p><p>Orders</p><p>Visitors</p></div></figure>
<figure><figcaption><code>zx-reveal-items</code></figcaption><ul class="zx-reveal-items">${each(["Ada", "Grace", "Linus", "Margaret", "Dennis"], (name) => `<li>${name}</li>`)}</ul></figure>
<figure><figcaption><code>zx-reveal-landing</code></figcaption><div class="zx-reveal-landing"><div><strong>Ship faster</strong><p>One interface in every framework.</p><p>Start today.</p></div></div></figure>
</div>
</div>`;

const scroll = () => `<div class="demo scroll-demo" lang="en">
<ul class="scroll-y" data-zx-scroll-fade="y" tabindex="0" aria-label="Vertical scroll example">${each(range(24), (row) => `<li>Row ${row}</li>`)}</ul>
<ul class="scroll-x" data-zx-scroll-fade="x" tabindex="0" aria-label="Horizontal scroll example">${each(range(16), (tag) => `<li>Tag ${tag}</li>`)}</ul>
</div>`;

const sizes = () => `<div class="demo sizes-demo" lang="en">${each(
  ["default", "compact"],
  (size) => `<figure data-zx-size="${size}"><figcaption><code>data-zx-size="${size}"</code></figcaption>
<div class="size-toolbar"><span class="size-field">Search files</span><button type="button" class="size-button">Filter</button><button type="button" class="size-button primary">New</button></div>
<ul class="demo-list size-menu" data-glide="button">${each(MENU, (name) => `<li><button type="button">${name}</button></li>`)}</ul>
</figure>`,
)}</div>`;

const surfaces = (levels: number) => `<div class="demo surfaces-demo" lang="en">${each(
  ["light", "dark"],
  (theme) => `<figure data-zx-theme="${theme}"><figcaption>${theme === "light" ? "Light" : "Dark"}</figcaption><ul>${each(
    range(levels),
    (level) => `<li style="background: var(--zx-surface-${level}); box-shadow: var(--zx-shadow-${level})">surface-${level}</li>`,
  )}</ul></figure>`,
)}</div>`;

const typography = () => `<div class="demo type-demo" lang="en">${each(
  ["default", "compact"],
  (size) => `<figure data-zx-size="${size}"><figcaption><code>data-zx-size="${size}"</code></figcaption>${each(
    Object.keys(typeScale.default) as TypeRoleName[],
    (role) => `<p class="zx-type-${role}${role === "display" ? " zx-weight-bold" : role === "title" || role === "subtitle" ? " zx-weight-semibold" : ""}">${role[0]?.toUpperCase()}${role.slice(1)}: quick brown fox</p>`,
  )}</figure>`,
)}</div>`;

const springs = () =>
  `<div class="demo springs">${each(["fast", "moderate", "slow"], (tier) => `<div class="spring" data-tier="${tier}"><code>${tier}</code><span><i></i></span></div>`)}<button type="button" class="button" data-springs data-i18n="play">${message("play").zh}</button></div>`;

export function demoMarkup(block: DemoBlock): string {
  switch (block.kind) {
    case "springs":
      return springs();
    case "hover":
      return hover();
    case "reveal":
      return reveal();
    case "scroll":
      return scroll();
    case "sizes":
      return sizes();
    case "typography":
      return typography();
    case "surfaces":
      return surfaces(block.levels);
  }
}
