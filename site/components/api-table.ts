// API 表。名称按目标换写法:Web 用 camelCase,Rust 用 snake_case。
import { both, escape, say } from "./html.ts";
import type { Component } from "./meta.ts";

/** 两种写法不同时都写进页面,按根元素的 data-framework 显示。 */
function propName(name: string) {
  const rust = name.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
  return rust === name ? `<code>${escape(name)}</code>` : `<code class="for-web">${escape(name)}</code><code class="for-rust">${escape(rust)}</code>`;
}

export function apiTables(parts: Component["parts"]): string {
  return parts
    .map(({ name, props }) => {
      const defaults = props.some((prop) => prop.default !== undefined);
      const rows = props
        .map(
          (prop) =>
            `<tr><th scope="row">${propName(prop.name)}</th><td><code class="type">${escape(prop.type)}</code></td>${
              defaults ? `<td>${prop.default === undefined ? "—" : `<code class="type">${escape(prop.default)}</code>`}</td>` : ""
            }<td>${both(prop.description)}</td></tr>`,
        )
        .join("");
      return `<h3 id="api-${escape(name)}" translate="no">${escape(name)}</h3>
<div class="table-scroll" role="region" tabindex="0" aria-labelledby="api-${escape(name)}"><table class="api">
<thead><tr><th scope="col">${say("prop")}</th><th scope="col">${say("type")}</th>${defaults ? `<th scope="col">${say("defaultValue")}</th>` : ""}<th scope="col">${say("propDescription")}</th></tr></thead>
<tbody>${rows}</tbody></table></div>`;
    })
    .join("\n");
}

export const apiSection = (parts: Component["parts"]) =>
  parts.length === 0 ? "" : `<section class="doc-section" aria-labelledby="api"><h2 id="api">${say("apiReference")}</h2>${apiTables(parts)}</section>`;
