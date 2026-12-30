/**
 * CodeBlock 的内置分词器,各目标的输出必须逐 token 相同。规则与用例见
 * `components/code-block/craft.md` 的 H2–H13。单次从左到右扫描,所有 `text` 拼起来等于输入。
 */

export type CodeTokenType =
  | "plain"
  | "keyword"
  | "string"
  | "comment"
  | "number"
  | "constant"
  | "property"
  | "function"
  | "type"
  | "attribute"
  | "tag"
  | "variable";

export interface CodeToken {
  type: CodeTokenType;
  text: string;
}

export type CodeLanguage = "ts" | "tsx" | "json" | "bash" | "css" | "html" | "rust" | "python";

const ALIASES: Record<string, CodeLanguage> = {
  ts: "ts",
  typescript: "ts",
  js: "ts",
  javascript: "ts",
  tsx: "tsx",
  jsx: "tsx",
  json: "json",
  jsonc: "json",
  bash: "bash",
  sh: "bash",
  shell: "bash",
  zsh: "bash",
  css: "css",
  html: "html",
  xml: "html",
  svg: "html",
  vue: "html",
  svelte: "html",
  rust: "rust",
  rs: "rust",
  python: "python",
  py: "python",
};

export function codeLanguage(name: string | undefined): CodeLanguage | null {
  if (!name) return null;
  const key = name.toLowerCase();
  return Object.hasOwn(ALIASES, key) ? (ALIASES[key] as CodeLanguage) : null;
}

type Emit = (type: CodeTokenType, text: string) => void;

const words = (list: string): ReadonlySet<string> => new Set(list.split(" "));

/** 从 `at` 处匹配粘性正则,返回匹配到的文字。 */
function match(pattern: RegExp, source: string, at: number): string | undefined {
  pattern.lastIndex = at;
  return pattern.exec(source)?.[0];
}

/** 跳过空白后 `at` 起的第一个字符的下标。 */
function skipSpace(source: string, at: number): number {
  while (at < source.length && /\s/.test(source[at] as string)) at++;
  return at;
}

/** `at` 之前跳过空白后的第一个字符的下标;没有返回 -1。 */
function previousIndex(source: string, at: number): number {
  let i = at - 1;
  while (i >= 0 && /\s/.test(source[i] as string)) i--;
  return i;
}

/** 到闭合引号(含)的结束下标;`\` 转义下一个字符。单行串未闭合时停在行尾。 */
function quoted(source: string, at: number, quote: string, multiline = false, escapes = true): number {
  let i = at + quote.length;
  while (i < source.length) {
    if (escapes && source[i] === "\\") i += 2;
    else if (source.startsWith(quote, i)) return i + quote.length;
    else if (!multiline && source[i] === "\n") return i;
    else i++;
  }
  return source.length;
}

/** 到 `closing`(含)的结束下标,未闭合时到文末。 */
function until(source: string, at: number, closing: string): number {
  const end = source.indexOf(closing, at);
  return end < 0 ? source.length : end + closing.length;
}

function lineEnd(source: string, at: number): number {
  const end = source.indexOf("\n", at);
  return end < 0 ? source.length : end;
}

const NUMBER =
  /0[xX][0-9a-fA-F_]+|0[bB][01_]+|0[oO][0-7_]+|(?:\d[\d_]*(?:\.\d[\d_]*)?|\.\d[\d_]*)(?:[eE][+-]?\d[\d_]*)?/y;
const WORD = /[\p{L}_][\p{L}\p{N}_]*/uy;
const SPACE = /\s+/y;

/* ── TS / TSX ── */

const TS_WORD = /[\p{L}_$][\p{L}\p{N}_$]*/uy;
const TS_KEYWORDS = words(
  "abstract any as asserts async await break case catch class const continue debugger declare default delete do else enum export extends finally for from function get if implements import in infer instanceof interface is keyof let module namespace new of override private protected public readonly return satisfies set static super switch this throw try type typeof var void while with yield",
);
const TS_CONSTANTS = words("true false null undefined NaN Infinity");
const TS_TYPES = words("string number boolean object symbol bigint never unknown");
const REGEX = /\/(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\n[])+\/[a-z]*/y;
const TAG_START = /<(?=[\p{L}_$/>])/uy;
const GENERIC = /<[\p{L}_$][\p{L}\p{N}_$]*(?:,|\s+extends\b)/uy;
const JSX_NAME = /[\p{L}_$][\p{L}\p{N}_$.:-]*/uy;
const JSX_TEXT = /[^<{]+/y;

function scanTs(source: string, start: number, emit: Emit, jsx: boolean, inBrace: boolean): number {
  let at = start;
  let depth = 0;
  /** 前一个记号:空串表示无;关键字记作 `keyword:x`;相连的标点拼在一起;其他为 `value`。 */
  let last = inBrace ? "{" : "";
  let punctEnd = -1;

  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };

  /** `${…}` 与 JSX 的 `{…}`:`at` 停在开括号后。 */
  const nested = () => {
    at = scanTs(source, at, emit, jsx, true);
    if (source[at] === "}") take("plain", at + 1);
  };

  while (at < source.length) {
    const char = source[at] as string;
    const space = match(SPACE, source, at);
    if (space) {
      take("plain", at + space.length);
      continue;
    }
    if (source.startsWith("//", at)) {
      take("comment", lineEnd(source, at));
      continue;
    }
    if (source.startsWith("/*", at)) {
      take("comment", until(source, at + 2, "*/"));
      continue;
    }
    if (char === "'" || char === '"') {
      take("string", quoted(source, at, char));
      last = "value";
      continue;
    }
    if (char === "`") {
      let end = at + 1;
      while (end < source.length && source[end] !== "`") {
        if (source[end] === "\\") end += 2;
        else if (source.startsWith("${", end)) {
          take("string", end);
          take("plain", at + 2);
          nested();
          end = at;
        } else end++;
      }
      take("string", Math.min(end + 1, source.length));
      last = "value";
      continue;
    }
    if (jsx && char === "<" && match(TAG_START, source, at) && !match(GENERIC, source, at)) {
      if (last === "" || last === "keyword:return" || /(?:[({=,?:]|&&|\|\||=>)$/.test(last)) {
        at = scanJsx(source, at, emit);
        last = "value";
        continue;
      }
    }
    if (char === "/" && (last === "" || last.startsWith("keyword:") || (last !== "value" && !/[)\]}]$/.test(last)))) {
      const regex = match(REGEX, source, at);
      if (regex) {
        take("string", at + regex.length);
        last = "value";
        continue;
      }
    }
    const number = match(NUMBER, source, at);
    if (number) {
      take("number", at + number.length + (source[at + number.length] === "n" ? 1 : 0));
      last = "value";
      continue;
    }
    const word = match(TS_WORD, source, at);
    if (word) {
      const before = previousIndex(source, at);
      const after = source[skipSpace(source, at + word.length)];
      const member = source[before] === "." && !source.startsWith("...", before - 2);
      let type: CodeTokenType = "plain";
      if (member) type = after === "(" ? "function" : "property";
      else if ((source[before] === "{" || source[before] === ",") && after === ":") type = "property";
      else if (TS_KEYWORDS.has(word)) type = "keyword";
      else if (TS_CONSTANTS.has(word)) type = "constant";
      else if (TS_TYPES.has(word)) type = "type";
      else if (after === "(") type = "function";
      else if (/^\p{Lu}/u.test(word)) type = "type";
      last = type === "keyword" ? `keyword:${word}` : "value";
      take(type, at + word.length);
      continue;
    }
    if (inBrace) {
      if (char === "{") depth++;
      else if (char === "}") {
        if (depth === 0) return at;
        depth--;
      }
    }
    last = punctEnd === at && last !== "value" && !last.startsWith("keyword:") ? last + char : char;
    take("plain", at + 1);
    punctEnd = at;
  }
  return at;
}

/** 从标签的 `<` 读到整个元素闭合。 */
function scanJsx(source: string, start: number, emit: Emit): number {
  let at = start;
  let depth = 0;
  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  const nested = () => {
    take("plain", at + 1);
    at = scanTs(source, at, emit, true, true);
    if (source[at] === "}") take("plain", at + 1);
  };

  while (at < source.length) {
    if (source[at] === "{") {
      nested();
      continue;
    }
    if (!match(TAG_START, source, at)) {
      const text = match(JSX_TEXT, source, at);
      take("plain", at + (text?.length ?? 1));
      continue;
    }
    const closing = source[at + 1] === "/";
    take("plain", at + (closing ? 2 : 1));
    const name = match(JSX_NAME, source, at);
    if (name) take(/^\p{Lu}/u.test(name) ? "type" : "tag", at + name.length);
    let selfClosing = false;
    while (at < source.length) {
      const char = source[at] as string;
      if (char === ">") {
        take("plain", at + 1);
        break;
      }
      if (source.startsWith("/>", at)) {
        take("plain", at + 2);
        selfClosing = true;
        break;
      }
      if (char === "{") nested();
      else if (char === '"' || char === "'") take("string", quoted(source, at, char, true, false));
      else {
        const attribute = match(JSX_NAME, source, at);
        if (attribute) take("attribute", at + attribute.length);
        else take("plain", at + 1);
      }
    }
    if (closing) depth--;
    else if (!selfClosing) depth++;
    if (depth <= 0) return at;
  }
  return at;
}

/* ── JSON ── */

function scanJson(source: string, emit: Emit): void {
  let at = 0;
  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  while (at < source.length) {
    if (source.startsWith("//", at)) {
      take("comment", lineEnd(source, at));
      continue;
    }
    if (source.startsWith("/*", at)) {
      take("comment", until(source, at + 2, "*/"));
      continue;
    }
    if (source[at] === '"') {
      const end = quoted(source, at, '"');
      take(source[skipSpace(source, end)] === ":" ? "property" : "string", end);
      continue;
    }
    const negative = source[at] === "-" ? 1 : 0;
    const number = match(NUMBER, source, at + negative);
    if (number) {
      take("number", at + negative + number.length);
      continue;
    }
    const word = match(WORD, source, at);
    if (word) take(word === "true" || word === "false" || word === "null" ? "constant" : "plain", at + word.length);
    else take("plain", at + 1);
  }
}

/* ── Bash ── */

const BASH_KEYWORDS = words(
  "if then else elif fi for while until do done case esac in function return exit local export readonly unset set source",
);
const BASH_VARIABLE = /\$(?:\{[^}]*\}?|[\p{L}_][\p{L}\p{N}_]*|[0-9@?#*])/uy;
const BASH_ASSIGN = /[\p{L}_][\p{L}\p{N}_]*(?==)/uy;
const BASH_WORD = /[^\s|&;()<>'"$`=\\]+/y;
const BASH_SEPARATOR = /&&|\|\||\||;|\(/y;

function scanBash(source: string, emit: Emit): void {
  let at = 0;
  let command = true;
  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  while (at < source.length) {
    const char = source[at] as string;
    const previous = at === 0 ? "\n" : (source[at - 1] as string);
    const space = match(SPACE, source, at);
    if (space) {
      if (space.includes("\n")) command = true;
      take("plain", at + space.length);
      continue;
    }
    if (char === "#" && /[\s;]/.test(previous)) {
      take("comment", lineEnd(source, at));
      continue;
    }
    if (char === "\\") {
      take("plain", Math.min(at + 2, source.length));
      continue;
    }
    if (char === "'") {
      take("string", quoted(source, at, "'", true, false));
      command = false;
      continue;
    }
    if (char === '"') {
      let end = at + 1;
      while (end < source.length && source[end] !== '"') {
        if (source[end] === "\\") {
          end += 2;
          continue;
        }
        const variable = source[end] === "$" ? match(BASH_VARIABLE, source, end) : undefined;
        if (variable) {
          take("string", end);
          take("variable", end + variable.length);
          end = at;
        } else end++;
      }
      take("string", Math.min(end + 1, source.length));
      command = false;
      continue;
    }
    if (source.startsWith("$(", at)) {
      take("plain", at + 2);
      command = true;
      continue;
    }
    const variable = match(BASH_VARIABLE, source, at);
    if (variable) {
      take("variable", at + variable.length);
      command = false;
      continue;
    }
    const separator = match(BASH_SEPARATOR, source, at);
    if (separator) {
      take("plain", at + separator.length);
      command = true;
      continue;
    }
    const assigned = command ? match(BASH_ASSIGN, source, at) : undefined;
    if (assigned) {
      take("variable", at + assigned.length);
      command = false;
      continue;
    }
    const word = match(BASH_WORD, source, at);
    if (!word) {
      take("plain", at + 1);
      command = false;
      continue;
    }
    let type: CodeTokenType = "plain";
    if (BASH_KEYWORDS.has(word)) type = "keyword";
    else if (command) type = "function";
    else if (word.startsWith("-") && /\s/.test(previous)) type = "constant";
    else if (match(NUMBER, word, 0) === word) type = "number";
    take(type, at + word.length);
    command = word === "then" || word === "do" || word === "else";
  }
}

/* ── CSS ── */

const CSS_IMPORTANT = /![ \t]*important\b/iy;
const CSS_AT = /@[\p{L}-]+/uy;
const CSS_VARIABLE = /--[\p{L}\p{N}_-]+/uy;
const CSS_SELECTOR = /[.#]-?[\p{L}_][\p{L}\p{N}_-]*|::?-?[\p{L}-]+|\[[^\]\n]*\]?/uy;
const CSS_NAME = /-?[\p{L}_][\p{L}\p{N}_-]*/uy;
const CSS_HEX = /#[0-9a-fA-F]+\b/y;
const CSS_NUMBER = /-?(?:\d*\.)?\d+(?:e[+-]?\d+)?(?:px|em|rem|%|vh|vw|ch|fr|ms|s|deg)?/iy;

function scanCss(source: string, emit: Emit): void {
  let at = 0;
  let depth = 0;
  // 下一个 `{` `;` `}` 的位置与它意味着的上下文;位置没走过它之前一直有效,整体仍是线性的。
  let boundary = -1;
  let selecting = true;

  function inSelector(): boolean {
    if (at <= boundary) return selecting;
    let i = at;
    for (; i < source.length; i++) {
      const char = source[i] as string;
      if (char === "{" || char === ";" || char === "}") break;
      if (char === '"' || char === "'") i = quoted(source, i, char) - 1;
      else if (source.startsWith("/*", i)) i = until(source, i + 2, "*/") - 1;
    }
    boundary = i;
    selecting = i >= source.length ? depth === 0 : source[i] === "{";
    return selecting;
  }

  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  const sticky = (type: CodeTokenType, pattern: RegExp): boolean => {
    const found = match(pattern, source, at);
    if (found) take(type, at + found.length);
    return found !== undefined;
  };

  while (at < source.length) {
    const char = source[at] as string;
    if (sticky("plain", SPACE)) continue;
    if (source.startsWith("/*", at)) {
      take("comment", until(source, at + 2, "*/"));
      continue;
    }
    if (char === '"' || char === "'") {
      take("string", quoted(source, at, char));
      continue;
    }
    if (sticky("keyword", CSS_AT) || sticky("keyword", CSS_IMPORTANT) || sticky("variable", CSS_VARIABLE)) continue;
    if (char === "{" || char === "}") {
      depth = Math.max(0, depth + (char === "{" ? 1 : -1));
      take("plain", at + 1);
      continue;
    }
    if (inSelector()) {
      if (sticky("attribute", CSS_SELECTOR) || sticky("tag", CSS_NAME)) continue;
    } else {
      if (sticky("constant", CSS_HEX) || sticky("number", CSS_NUMBER)) continue;
      const name = match(CSS_NAME, source, at);
      if (name) {
        const end = at + name.length;
        if (source[end] === "(") take("function", end);
        else take(source[skipSpace(source, end)] === ":" ? "property" : "constant", end);
        continue;
      }
    }
    take("plain", at + 1);
  }
}

/* ── HTML ── */

const HTML_TAG = /<\/?(?=[\p{L}])/uy;
const HTML_TAG_NAME = /[\p{L}][\p{L}\p{N}:._-]*/uy;
const HTML_ATTRIBUTE = /[^\s"'<>/=]+/y;
const HTML_UNQUOTED = /[^\s"'=<>`]+/y;
const HTML_ENTITY = /&(?:#\d+|#x[0-9a-fA-F]+|[\p{L}\p{N}]+);/uy;
const HTML_TEXT = /[^<&]+/y;

function scanHtml(source: string, emit: Emit): void {
  let at = 0;
  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  while (at < source.length) {
    if (source.startsWith("<!--", at)) {
      take("comment", until(source, at + 4, "-->"));
      continue;
    }
    if (source.startsWith("<!", at)) {
      take("keyword", until(source, at + 2, ">"));
      continue;
    }
    const open = match(HTML_TAG, source, at);
    if (!open) {
      const entity = match(HTML_ENTITY, source, at);
      if (entity) take("constant", at + entity.length);
      else take("plain", at + (match(HTML_TEXT, source, at)?.length ?? 1));
      continue;
    }
    take("plain", at + open.length);
    const name = match(HTML_TAG_NAME, source, at) as string;
    take("tag", at + name.length);
    let value = false;
    let closed = false;
    while (at < source.length && !closed) {
      const char = source[at] as string;
      const space = match(SPACE, source, at);
      if (space) take("plain", at + space.length);
      else if (char === ">") {
        take("plain", at + 1);
        closed = true;
      } else if (source.startsWith("/>", at)) {
        take("plain", at + 2);
        break;
      } else if (char === "<") break;
      else if (char === '"' || char === "'") {
        take("string", quoted(source, at, char, true, false));
        value = false;
      } else if (char === "=") {
        take("plain", at + 1);
        value = true;
      } else {
        const found = match(value ? HTML_UNQUOTED : HTML_ATTRIBUTE, source, at);
        take(found ? (value ? "string" : "attribute") : "plain", at + (found?.length ?? 1));
        value = false;
      }
    }
    const raw = name.toLowerCase();
    if (closed && open === "<" && (raw === "script" || raw === "style")) {
      const closing = new RegExp(`</${raw}`, "ig");
      closing.lastIndex = at;
      const end = closing.exec(source)?.index ?? source.length;
      const inner = source.slice(at, end);
      if (raw === "script") scanTs(inner, 0, emit, false, false);
      else scanCss(inner, emit);
      at = end;
    }
  }
}

/* ── Rust ── */

const RUST_KEYWORDS = words(
  "as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while",
);
const RUST_CONSTANTS = words("true false None");
const RUST_TYPES = words("bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64");
const RUST_RAW = /b?r(#*)"/y;
const RUST_CHAR = /b?'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]*\}|.)|[^\\'\n])'/y;
const RUST_LIFETIME = /'[\p{L}_][\p{L}\p{N}_]*/uy;
const RUST_MACRO = /[\p{L}_][\p{L}\p{N}_]*!(?!=)/uy;
const RUST_SUFFIX = /_?(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)/y;

function scanRust(source: string, emit: Emit): void {
  let at = 0;
  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  while (at < source.length) {
    const char = source[at] as string;
    if (source.startsWith("//", at)) {
      take("comment", lineEnd(source, at));
      continue;
    }
    if (source.startsWith("/*", at)) {
      let depth = 1;
      let end = at + 2;
      while (end < source.length && depth > 0) {
        if (source.startsWith("/*", end)) {
          depth++;
          end += 2;
        } else if (source.startsWith("*/", end)) {
          depth--;
          end += 2;
        } else end++;
      }
      take("comment", end);
      continue;
    }
    RUST_RAW.lastIndex = at;
    const raw = RUST_RAW.exec(source);
    if (raw) {
      take("string", until(source, at + raw[0].length, `"${raw[1] ?? ""}`));
      continue;
    }
    if (char === '"' || (char === "b" && source[at + 1] === '"')) {
      take("string", quoted(source, char === "b" ? at + 1 : at, '"', true));
      continue;
    }
    const literal = match(RUST_CHAR, source, at);
    if (literal) {
      take("string", at + literal.length);
      continue;
    }
    const lifetime = match(RUST_LIFETIME, source, at);
    if (lifetime) {
      take("type", at + lifetime.length);
      continue;
    }
    if (source.startsWith("#[", at) || source.startsWith("#![", at)) {
      let depth = 0;
      let end = source.indexOf("[", at);
      for (; end < source.length; end++) {
        if (source[end] === '"') end = quoted(source, end, '"', true) - 1;
        else if (source[end] === "[") depth++;
        else if (source[end] === "]" && --depth === 0) break;
      }
      take("attribute", Math.min(end + 1, source.length));
      continue;
    }
    const macro = match(RUST_MACRO, source, at);
    if (macro) {
      take("function", at + macro.length);
      continue;
    }
    const number = match(NUMBER, source, at);
    if (number) {
      const end = at + number.length;
      take("number", end + (match(RUST_SUFFIX, source, end)?.length ?? 0));
      continue;
    }
    const word = match(WORD, source, at);
    if (!word) {
      take("plain", at + 1);
      continue;
    }
    const before = previousIndex(source, at);
    let type: CodeTokenType = "plain";
    if (RUST_KEYWORDS.has(word)) type = "keyword";
    else if (RUST_CONSTANTS.has(word)) type = "constant";
    else if (RUST_TYPES.has(word)) type = "type";
    else if (source[skipSpace(source, at + word.length)] === "(") type = "function";
    else if (source[before] === "." && source[before - 1] !== ".") type = "property";
    else if (/^\p{Lu}[\p{Lu}\p{N}_]+$/u.test(word)) type = "constant";
    else if (/^\p{Lu}/u.test(word)) type = "type";
    take(type, at + word.length);
  }
}

/* ── Python ── */

const PY_KEYWORDS = words(
  "and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield",
);
const PY_CONSTANTS = words("True False None");
const PY_STRING = /(?:rb|br|fr|rf|r|b|f|u)?("""|'''|"|')/iy;
const PY_DECORATOR = /@[\p{L}_][\p{L}\p{N}_]*/uy;

/** 行首的 `match` / `case`,且这一行(去掉注释)以 `:` 结尾。 */
function softKeyword(source: string, at: number): boolean {
  if (source.slice(source.lastIndexOf("\n", at - 1) + 1, at).trim() !== "") return false;
  return source.slice(at, lineEnd(source, at)).replace(/#.*$/, "").trimEnd().endsWith(":");
}

function scanPython(source: string, start: number, emit: Emit, inBrace: boolean): number {
  let at = start;
  let depth = 0;
  let afterClass = false;
  const take = (type: CodeTokenType, end: number) => {
    emit(type, source.slice(at, end));
    at = end;
  };
  while (at < source.length) {
    const char = source[at] as string;
    const space = match(SPACE, source, at);
    if (space) {
      take("plain", at + space.length);
      continue;
    }
    if (char === "#") {
      take("comment", lineEnd(source, at));
      continue;
    }
    PY_STRING.lastIndex = at;
    const string = PY_STRING.exec(source);
    if (string) {
      const quote = string[1] as string;
      const prefix = string[0].slice(0, -quote.length);
      const multiline = quote.length === 3;
      const body = at + prefix.length;
      if (!/f/i.test(prefix)) {
        take("string", quoted(source, body, quote, multiline));
        continue;
      }
      let end = body + quote.length;
      while (end < source.length && !source.startsWith(quote, end) && (multiline || source[end] !== "\n")) {
        if (source[end] === "\\" || source.startsWith("{{", end) || source.startsWith("}}", end)) end += 2;
        else if (source[end] === "{") {
          take("string", end);
          take("plain", end + 1);
          at = scanPython(source, at, emit, true);
          if (source[at] === "}") take("plain", at + 1);
          end = at;
        } else end++;
      }
      take("string", source.startsWith(quote, end) ? end + quote.length : Math.min(end, source.length));
      continue;
    }
    if (char === "@" && source.slice(source.lastIndexOf("\n", at - 1) + 1, at).trim() === "") {
      const decorator = match(PY_DECORATOR, source, at);
      if (decorator) {
        take("function", at + decorator.length);
        continue;
      }
    }
    const number = match(NUMBER, source, at);
    if (number) {
      const end = at + number.length;
      take("number", end + (/[jJ]/.test(source[end] ?? "") ? 1 : 0));
      continue;
    }
    const word = match(WORD, source, at);
    if (word) {
      const before = previousIndex(source, at);
      let type: CodeTokenType = "plain";
      if (PY_KEYWORDS.has(word) || ((word === "match" || word === "case") && softKeyword(source, at))) type = "keyword";
      else if (PY_CONSTANTS.has(word)) type = "constant";
      else if (word === "self" || word === "cls") type = "variable";
      else if (afterClass) type = "type";
      else if (source[skipSpace(source, at + word.length)] === "(") type = "function";
      else if (source[before] === ".") type = "property";
      else if (/^\p{Lu}/u.test(word)) type = "type";
      afterClass = word === "class";
      take(type, at + word.length);
      continue;
    }
    if (inBrace) {
      if (char === "(" || char === "[" || char === "{") depth++;
      else if (char === ")" || char === "]") depth--;
      else if (char === "}") {
        if (depth <= 0) return at;
        depth--;
      }
    }
    take("plain", at + 1);
  }
  return at;
}

/** 相邻同类合并。未知语言整段是 `plain`。 */
export function tokenize(code: string, language: string | undefined): CodeToken[] {
  const tokens: CodeToken[] = [];
  const emit: Emit = (type, text) => {
    if (!text) return;
    const last = tokens[tokens.length - 1];
    if (last && last.type === type) last.text += text;
    else tokens.push({ type, text });
  };
  switch (codeLanguage(language)) {
    case "ts":
      scanTs(code, 0, emit, false, false);
      break;
    case "tsx":
      scanTs(code, 0, emit, true, false);
      break;
    case "json":
      scanJson(code, emit);
      break;
    case "bash":
      scanBash(code, emit);
      break;
    case "css":
      scanCss(code, emit);
      break;
    case "html":
      scanHtml(code, emit);
      break;
    case "rust":
      scanRust(code, emit);
      break;
    case "python":
      scanPython(code, 0, emit, false);
      break;
    default:
      emit("plain", code);
  }
  return tokens;
}

/** 按换行切开,跨行的 token 每行保留类型。 */
export function tokenLines(tokens: readonly CodeToken[]): CodeToken[][] {
  let line: CodeToken[] = [];
  const lines = [line];
  for (const { type, text } of tokens) {
    let from = 0;
    for (let end = text.indexOf("\n"); end >= 0; end = text.indexOf("\n", from)) {
      if (end > from) line.push({ type, text: text.slice(from, end) });
      lines.push((line = []));
      from = end + 1;
    }
    if (from < text.length) line.push({ type, text: from ? text.slice(from) : text });
  }
  return lines;
}
