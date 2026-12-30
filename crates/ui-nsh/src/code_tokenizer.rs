//! `CodeBlock` 的内置分词器。规则与用例见 `components/code-block/craft.md` 的 H2–H13,
//! 各目标的输出逐 token 相同。单次从左到右扫描,所有区间首尾相接、拼起来就是输入。

use std::ops::Range;

use crate::tokens::Palette;

#[cfg(test)]
mod tests;

/// token 类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeTokenType {
    Plain,
    Keyword,
    String,
    Comment,
    Number,
    Constant,
    Property,
    Function,
    Type,
    Attribute,
    Tag,
    Variable,
}

impl CodeTokenType {
    /// 这类 token 在配色里的颜色;`Plain` 是前景色。
    pub fn pick(self) -> fn(&Palette) -> u32 {
        match self {
            Self::Plain => |p| p.foreground,
            Self::Keyword => |p| p.code_keyword,
            Self::String => |p| p.code_string,
            Self::Comment => |p| p.code_comment,
            Self::Number => |p| p.code_number,
            Self::Constant => |p| p.code_constant,
            Self::Property => |p| p.code_property,
            Self::Function => |p| p.code_function,
            Self::Type => |p| p.code_type,
            Self::Attribute => |p| p.code_attribute,
            Self::Tag => |p| p.code_tag,
            Self::Variable => |p| p.code_variable,
        }
    }
}

/// 一段同类文字,`range` 是在原文里的字节区间。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeToken {
    pub kind: CodeTokenType,
    pub range: Range<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeLanguage {
    Ts,
    Tsx,
    Json,
    Bash,
    Css,
    Html,
    Rust,
    Python,
}

/// 语言名(不分大小写)到语言;认不出返回 `None`。
pub fn code_language(name: &str) -> Option<CodeLanguage> {
    use CodeLanguage::*;
    const ALIASES: [(&str, CodeLanguage); 21] = [
        ("ts", Ts),
        ("typescript", Ts),
        ("js", Ts),
        ("javascript", Ts),
        ("tsx", Tsx),
        ("jsx", Tsx),
        ("json", Json),
        ("jsonc", Json),
        ("bash", Bash),
        ("sh", Bash),
        ("shell", Bash),
        ("zsh", Bash),
        ("css", Css),
        ("html", Html),
        ("xml", Html),
        ("svg", Html),
        ("vue", Html),
        ("svelte", Html),
        ("rust", Rust),
        ("rs", Rust),
        ("python", Python),
    ];
    if name.eq_ignore_ascii_case("py") {
        return Some(Python);
    }
    ALIASES
        .iter()
        .find(|(alias, _)| name.eq_ignore_ascii_case(alias))
        .map(|&(_, language)| language)
}

/// 分词。相邻同类合并;语言缺省或认不出时整段是 `Plain`。
pub fn tokenize(code: &str, language: Option<&str>) -> Vec<CodeToken> {
    let mut out = Vec::new();
    let mut scan = Scan { src: code, base: 0, at: 0, out: &mut out };
    match language.and_then(code_language) {
        Some(CodeLanguage::Ts) => scan.ts(false, false),
        Some(CodeLanguage::Tsx) => scan.ts(true, false),
        Some(CodeLanguage::Json) => scan.json(),
        Some(CodeLanguage::Bash) => scan.bash(),
        Some(CodeLanguage::Css) => scan.css(),
        Some(CodeLanguage::Html) => scan.html(),
        Some(CodeLanguage::Rust) => scan.rust(),
        Some(CodeLanguage::Python) => scan.python(false),
        None => scan.take(CodeTokenType::Plain, code.len()),
    }
    out
}

/// 按换行切开,跨行的 token 每行保留类型;区间仍指向原文,不含换行符。
pub fn token_lines(code: &str, tokens: &[CodeToken]) -> Vec<(Range<usize>, Vec<CodeToken>)> {
    let mut lines = vec![(0..0, Vec::new())];
    for token in tokens {
        let mut from = token.range.start;
        while let Some(found) = code[from..token.range.end].find('\n') {
            let end = from + found;
            let (range, line) = lines.last_mut().expect("至少一行");
            if end > from {
                line.push(CodeToken { kind: token.kind, range: from..end });
            }
            range.end = end;
            from = end + 1;
            lines.push((from..from, Vec::new()));
        }
        let (range, line) = lines.last_mut().expect("至少一行");
        if from < token.range.end {
            line.push(CodeToken { kind: token.kind, range: from..token.range.end });
        }
        range.end = token.range.end;
    }
    lines
}

fn word_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

fn word_part(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn ts_start(c: char) -> bool {
    word_start(c) || c == '$'
}

fn ts_part(c: char) -> bool {
    word_part(c) || c == '$'
}

/// `text` 开头满足 `keep` 的字节数。
fn run(text: &str, keep: impl Fn(char) -> bool) -> usize {
    text.find(|c| !keep(c)).unwrap_or(text.len())
}

/// `[\p{L}_][\p{L}\p{N}_]*`
fn word_len(text: &str) -> usize {
    match text.chars().next() {
        Some(c) if word_start(c) => run(text, word_part),
        _ => 0,
    }
}

fn starts_with_char(text: &str, test: impl Fn(char) -> bool) -> bool {
    text.chars().next().is_some_and(test)
}

/// 带 `_` 分隔的数字串:首字符必须是数字。
fn digits(text: &str) -> usize {
    match text.bytes().next() {
        Some(b) if b.is_ascii_digit() => run(text, |c| c.is_ascii_digit() || c == '_'),
        _ => 0,
    }
}

/// `0x… | 0b… | 0o… | 十进制[.小数][e±指数] | .小数`。
fn number_len(text: &str) -> usize {
    let bytes = text.as_bytes();
    if bytes.first() == Some(&b'0') && bytes.len() > 2 {
        let radix: Option<fn(char) -> bool> = match bytes[1] {
            b'x' | b'X' => Some(|c| c.is_ascii_hexdigit() || c == '_'),
            b'b' | b'B' => Some(|c| matches!(c, '0' | '1' | '_')),
            b'o' | b'O' => Some(|c| matches!(c, '0'..='7' | '_')),
            _ => None,
        };
        if let Some(radix) = radix {
            let len = run(&text[2..], radix);
            if len > 0 {
                return 2 + len;
            }
        }
    }
    let mut len = digits(text);
    if len > 0 {
        if text[len..].starts_with('.') {
            let fraction = digits(&text[len + 1..]);
            if fraction > 0 {
                len += 1 + fraction;
            }
        }
    } else {
        if !text.starts_with('.') {
            return 0;
        }
        let fraction = digits(&text[1..]);
        if fraction == 0 {
            return 0;
        }
        len = 1 + fraction;
    }
    let rest = &text[len..];
    if rest.starts_with(['e', 'E']) {
        let sign = usize::from(rest[1..].starts_with(['+', '-']));
        let exponent = digits(&rest[1 + sign..]);
        if exponent > 0 {
            len += 1 + sign + exponent;
        }
    }
    len
}

fn one_of(word: &str, list: &str) -> bool {
    list.split(' ').any(|item| item == word)
}

/// TS 里前一个记号。
#[derive(Clone, Copy, PartialEq)]
enum Last<'a> {
    None,
    Keyword(&'a str),
    Value,
    /// 相连标点的末两个字符。
    Punct(char, char),
}

struct Scan<'a, 'o> {
    src: &'a str,
    /// `src` 在原文里的起点。
    base: usize,
    at: usize,
    out: &'o mut Vec<CodeToken>,
}

impl<'a> Scan<'a, '_> {
    fn take(&mut self, kind: CodeTokenType, end: usize) {
        let mut end = end.min(self.src.len());
        while !self.src.is_char_boundary(end) {
            end += 1;
        }
        if end <= self.at {
            return;
        }
        let range = self.base + self.at..self.base + end;
        match self.out.last_mut() {
            Some(last) if last.kind == kind && last.range.end == range.start => {
                last.range.end = range.end;
            }
            _ => self.out.push(CodeToken { kind, range }),
        }
        self.at = end;
    }

    /// 吃一个字符记 `kind`。
    fn step(&mut self, kind: CodeTokenType) {
        let len = self.current().map_or(1, char::len_utf8);
        self.take(kind, self.at + len);
    }

    fn done(&self) -> bool {
        self.at >= self.src.len()
    }

    fn rest(&self) -> &'a str {
        &self.src[self.at.min(self.src.len())..]
    }

    fn current(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// 跳过空白后 `from` 起的第一个字符。
    fn next_char(&self, from: usize) -> Option<char> {
        self.src[from..].trim_start().chars().next()
    }

    /// `at` 之前跳过空白后的文字。
    fn before(&self) -> &'a str {
        self.src[..self.at].trim_end()
    }

    /// 当前位置之前,本行是否只有空白。
    fn line_start(&self) -> bool {
        let head = &self.src[..self.at];
        let from = head.rfind('\n').map_or(0, |found| found + 1);
        head[from..].trim().is_empty()
    }

    fn space(&mut self) -> bool {
        let len = run(self.rest(), char::is_whitespace);
        self.take(CodeTokenType::Plain, self.at + len);
        len > 0
    }

    /// 到闭合引号(含)的结束位置;单行串未闭合时停在行尾。
    fn quoted(&self, at: usize, quote: &str, multiline: bool, escapes: bool) -> usize {
        let mut chars = self.src[at + quote.len()..].char_indices();
        while let Some((i, c)) = chars.next() {
            let i = at + quote.len() + i;
            if escapes && c == '\\' {
                chars.next();
            } else if self.src[i..].starts_with(quote) {
                return i + quote.len();
            } else if !multiline && c == '\n' {
                return i;
            }
        }
        self.src.len()
    }

    /// 到 `closing`(含)的结束位置,未闭合时到文末。
    fn until(&self, at: usize, closing: &str) -> usize {
        self.src[at..]
            .find(closing)
            .map_or(self.src.len(), |found| at + found + closing.len())
    }

    fn line_end(&self) -> usize {
        self.rest()
            .find('\n')
            .map_or(self.src.len(), |found| self.at + found)
    }

    /// `//` 与 `/* */` 注释。
    fn c_comment(&mut self) -> bool {
        let end = if self.rest().starts_with("//") {
            self.line_end()
        } else if self.rest().starts_with("/*") {
            self.until(self.at + 2, "*/")
        } else {
            return false;
        };
        self.take(CodeTokenType::Comment, end);
        true
    }

    /* ── TS / TSX ── */

    /// `${…}` 与 JSX 的 `{…}`:停在开括号后时调用。
    fn nested_ts(&mut self, jsx: bool) {
        self.ts(jsx, true);
        if self.current() == Some('}') {
            self.take(CodeTokenType::Plain, self.at + 1);
        }
    }

    fn ts(&mut self, jsx: bool, in_brace: bool) {
        use CodeTokenType as T;
        let mut depth = 0usize;
        let mut last = if in_brace { Last::Punct('\0', '{') } else { Last::None };
        let mut punct_end = usize::MAX;

        while let Some(c) = self.current() {
            if self.space() || self.c_comment() {
                continue;
            }
            if c == '\'' || c == '"' {
                let end = self.quoted(self.at, if c == '"' { "\"" } else { "'" }, false, true);
                self.take(T::String, end);
                last = Last::Value;
                continue;
            }
            if c == '`' {
                let mut end = self.at + 1;
                while end < self.src.len() && !self.src[end..].starts_with('`') {
                    if self.src[end..].starts_with('\\') {
                        end += 1 + self.src[end + 1..].chars().next().map_or(1, char::len_utf8);
                    } else if self.src[end..].starts_with("${") {
                        self.take(T::String, end);
                        self.take(T::Plain, self.at + 2);
                        self.nested_ts(jsx);
                        end = self.at;
                    } else {
                        end += self.src[end..].chars().next().map_or(1, char::len_utf8);
                    }
                }
                self.take(T::String, end + 1);
                last = Last::Value;
                continue;
            }
            if jsx && c == '<' && self.tag_start() && !self.generic() {
                let opens = match last {
                    Last::None | Last::Keyword("return") => true,
                    Last::Punct(a, b) => {
                        "({=,?:".contains(b) || matches!((a, b), ('&', '&') | ('|', '|') | ('=', '>'))
                    }
                    _ => false,
                };
                if opens {
                    self.jsx();
                    last = Last::Value;
                    continue;
                }
            }
            let regex_allowed = match last {
                Last::None | Last::Keyword(_) => true,
                Last::Punct(_, b) => !")]}".contains(b),
                Last::Value => false,
            };
            if c == '/' && regex_allowed {
                if let Some(len) = regex_len(self.rest()) {
                    self.take(T::String, self.at + len);
                    last = Last::Value;
                    continue;
                }
            }
            let number = number_len(self.rest());
            if number > 0 {
                let big = usize::from(self.src[self.at + number..].starts_with('n'));
                self.take(T::Number, self.at + number + big);
                last = Last::Value;
                continue;
            }
            if ts_start(c) {
                let len = run(self.rest(), ts_part);
                let word = &self.rest()[..len];
                let before = self.before();
                let after = self.next_char(self.at + len);
                let member = before.ends_with('.') && !before.ends_with("...");
                let kind = if member {
                    if after == Some('(') { T::Function } else { T::Property }
                } else if (before.ends_with('{') || before.ends_with(',')) && after == Some(':') {
                    T::Property
                } else if one_of(word, TS_KEYWORDS) {
                    T::Keyword
                } else if one_of(word, "true false null undefined NaN Infinity") {
                    T::Constant
                } else if one_of(word, "string number boolean object symbol bigint never unknown") {
                    T::Type
                } else if after == Some('(') {
                    T::Function
                } else if starts_with_char(word, char::is_uppercase) {
                    T::Type
                } else {
                    T::Plain
                };
                last = if kind == T::Keyword { Last::Keyword(word) } else { Last::Value };
                self.take(kind, self.at + len);
                continue;
            }
            if in_brace {
                if c == '{' {
                    depth += 1;
                } else if c == '}' {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
            }
            last = match last {
                Last::Punct(_, b) if punct_end == self.at => Last::Punct(b, c),
                _ => Last::Punct('\0', c),
            };
            self.step(T::Plain);
            punct_end = self.at;
        }
    }

    /// `<` 后接标识符、`/` 或 `>`。
    fn tag_start(&self) -> bool {
        let rest = self.rest();
        rest.starts_with('<')
            && starts_with_char(&rest[1..], |c| ts_start(c) || c == '/' || c == '>')
    }

    /// `<T,` 与 `<T extends` 是泛型。
    fn generic(&self) -> bool {
        let rest = &self.rest()[1..];
        if !starts_with_char(rest, ts_start) {
            return false;
        }
        let rest = &rest[run(rest, ts_part)..];
        if rest.starts_with(',') {
            return true;
        }
        let trimmed = rest.trim_start();
        trimmed.len() < rest.len()
            && trimmed
                .strip_prefix("extends")
                .is_some_and(|tail| !starts_with_char(tail, |c| c.is_ascii_alphanumeric() || c == '_'))
    }

    fn jsx_name(&self) -> usize {
        match self.current() {
            Some(c) if ts_start(c) => {
                run(self.rest(), |c| ts_part(c) || matches!(c, '.' | ':' | '-'))
            }
            _ => 0,
        }
    }

    /// 从标签的 `<` 读到整个元素闭合。
    fn jsx(&mut self) {
        use CodeTokenType as T;
        let mut depth = 0i32;
        while !self.done() {
            if self.current() == Some('{') {
                self.take(T::Plain, self.at + 1);
                self.nested_ts(true);
                continue;
            }
            if !self.tag_start() {
                let len = run(self.rest(), |c| c != '<' && c != '{');
                if len > 0 {
                    self.take(T::Plain, self.at + len);
                } else {
                    self.step(T::Plain);
                }
                continue;
            }
            let closing = self.rest().starts_with("</");
            self.take(T::Plain, self.at + if closing { 2 } else { 1 });
            let name = self.jsx_name();
            if name > 0 {
                let upper = starts_with_char(self.rest(), char::is_uppercase);
                self.take(if upper { T::Type } else { T::Tag }, self.at + name);
            }
            let mut self_closing = false;
            while let Some(c) = self.current() {
                if c == '>' {
                    self.take(T::Plain, self.at + 1);
                    break;
                }
                if self.rest().starts_with("/>") {
                    self.take(T::Plain, self.at + 2);
                    self_closing = true;
                    break;
                }
                if c == '{' {
                    self.take(T::Plain, self.at + 1);
                    self.nested_ts(true);
                } else if c == '"' || c == '\'' {
                    let end = self.quoted(self.at, if c == '"' { "\"" } else { "'" }, true, false);
                    self.take(T::String, end);
                } else {
                    let attribute = self.jsx_name();
                    if attribute > 0 {
                        self.take(T::Attribute, self.at + attribute);
                    } else {
                        self.step(T::Plain);
                    }
                }
            }
            if closing {
                depth -= 1;
            } else if !self_closing {
                depth += 1;
            }
            if depth <= 0 {
                return;
            }
        }
    }

    /* ── JSON ── */

    fn json(&mut self) {
        use CodeTokenType as T;
        while let Some(c) = self.current() {
            if self.c_comment() {
                continue;
            }
            if c == '"' {
                let end = self.quoted(self.at, "\"", false, true);
                let key = self.next_char(end) == Some(':');
                self.take(if key { T::Property } else { T::String }, end);
                continue;
            }
            let negative = usize::from(c == '-');
            let number = number_len(&self.rest()[negative..]);
            if number > 0 {
                self.take(T::Number, self.at + negative + number);
                continue;
            }
            let len = word_len(self.rest());
            if len > 0 {
                let constant = matches!(&self.rest()[..len], "true" | "false" | "null");
                self.take(if constant { T::Constant } else { T::Plain }, self.at + len);
            } else {
                self.step(T::Plain);
            }
        }
    }

    /* ── Bash ── */

    fn bash(&mut self) {
        use CodeTokenType as T;
        let mut command = true;
        while let Some(c) = self.current() {
            let previous = self.src[..self.at].chars().next_back().unwrap_or('\n');
            let len = run(self.rest(), char::is_whitespace);
            if len > 0 {
                command |= self.rest()[..len].contains('\n');
                self.take(T::Plain, self.at + len);
                continue;
            }
            if c == '#' && (previous.is_whitespace() || previous == ';') {
                let end = self.line_end();
                self.take(T::Comment, end);
                continue;
            }
            if c == '\\' {
                let next = self.rest()[1..].chars().next().map_or(0, char::len_utf8);
                self.take(T::Plain, self.at + 1 + next);
                continue;
            }
            if c == '\'' {
                let end = self.quoted(self.at, "'", true, false);
                self.take(T::String, end);
                command = false;
                continue;
            }
            if c == '"' {
                let mut end = self.at + 1;
                while end < self.src.len() && !self.src[end..].starts_with('"') {
                    if self.src[end..].starts_with('\\') {
                        end += 1 + self.src[end + 1..].chars().next().map_or(1, char::len_utf8);
                        continue;
                    }
                    let variable = bash_variable(&self.src[end..]);
                    if variable > 0 {
                        self.take(T::String, end);
                        self.take(T::Variable, end + variable);
                        end = self.at;
                    } else {
                        end += self.src[end..].chars().next().map_or(1, char::len_utf8);
                    }
                }
                self.take(T::String, end + 1);
                command = false;
                continue;
            }
            if self.rest().starts_with("$(") {
                self.take(T::Plain, self.at + 2);
                command = true;
                continue;
            }
            let variable = bash_variable(self.rest());
            if variable > 0 {
                self.take(T::Variable, self.at + variable);
                command = false;
                continue;
            }
            let separator = ["&&", "||", "|", ";", "("]
                .iter()
                .find(|item| self.rest().starts_with(**item));
            if let Some(separator) = separator {
                self.take(T::Plain, self.at + separator.len());
                command = true;
                continue;
            }
            let name = word_len(self.rest());
            if command && name > 0 && self.rest()[name..].starts_with('=') {
                self.take(T::Variable, self.at + name);
                command = false;
                continue;
            }
            let len = run(self.rest(), |c| !c.is_whitespace() && !"|&;()<>'\"$`=\\".contains(c));
            if len == 0 {
                self.step(T::Plain);
                command = false;
                continue;
            }
            let word = &self.rest()[..len];
            let kind = if one_of(word, BASH_KEYWORDS) {
                T::Keyword
            } else if command {
                T::Function
            } else if word.starts_with('-') && previous.is_whitespace() {
                T::Constant
            } else if number_len(word) == word.len() {
                T::Number
            } else {
                T::Plain
            };
            self.take(kind, self.at + len);
            command = matches!(word, "then" | "do" | "else");
        }
    }

    /* ── CSS ── */

    fn css(&mut self) {
        use CodeTokenType as T;
        let mut depth = 0usize;
        // 下一个 `{` `;` `}` 的位置与它意味着的上下文;位置没走过它之前一直有效,整体仍是线性的。
        let mut boundary: Option<usize> = None;
        let mut selecting = true;

        while let Some(c) = self.current() {
            if self.space() {
                continue;
            }
            if self.rest().starts_with("/*") {
                let end = self.until(self.at + 2, "*/");
                self.take(T::Comment, end);
                continue;
            }
            if c == '"' || c == '\'' {
                let end = self.quoted(self.at, if c == '"' { "\"" } else { "'" }, false, true);
                self.take(T::String, end);
                continue;
            }
            let rest = self.rest();
            if let Some(len) = css_at(rest).or_else(|| css_important(rest)) {
                self.take(T::Keyword, self.at + len);
                continue;
            }
            if let Some(name) = rest.strip_prefix("--") {
                let len = run(name, |c| word_part(c) || c == '-');
                if len > 0 {
                    self.take(T::Variable, self.at + 2 + len);
                    continue;
                }
            }
            if c == '{' || c == '}' {
                depth = if c == '{' { depth + 1 } else { depth.saturating_sub(1) };
                self.take(T::Plain, self.at + 1);
                continue;
            }
            if boundary.is_none_or(|boundary| self.at > boundary) {
                let found = self.css_boundary();
                boundary = Some(found);
                selecting = match self.src[found..].chars().next() {
                    Some(c) => c == '{',
                    None => depth == 0,
                };
            }
            if selecting {
                if let Some(len) = css_selector(rest) {
                    self.take(T::Attribute, self.at + len);
                    continue;
                }
                let name = css_name(rest);
                if name > 0 {
                    self.take(T::Tag, self.at + name);
                    continue;
                }
            } else {
                if let Some(hex) = rest.strip_prefix('#') {
                    let len = run(hex, |c| c.is_ascii_hexdigit());
                    let bounded = !starts_with_char(&hex[len..], |c| c.is_ascii_alphanumeric() || c == '_');
                    if len > 0 && bounded {
                        self.take(T::Constant, self.at + 1 + len);
                        continue;
                    }
                }
                if let Some(len) = css_number(rest) {
                    self.take(T::Number, self.at + len);
                    continue;
                }
                let name = css_name(rest);
                if name > 0 {
                    let end = self.at + name;
                    let kind = if self.src[end..].starts_with('(') {
                        T::Function
                    } else if self.next_char(end) == Some(':') {
                        T::Property
                    } else {
                        T::Constant
                    };
                    self.take(kind, end);
                    continue;
                }
            }
            self.step(T::Plain);
        }
    }

    fn css_boundary(&self) -> usize {
        let mut i = self.at;
        while let Some(c) = self.src[i..].chars().next() {
            if matches!(c, '{' | ';' | '}') {
                break;
            }
            i = if c == '"' || c == '\'' {
                self.quoted(i, if c == '"' { "\"" } else { "'" }, false, true)
            } else if self.src[i..].starts_with("/*") {
                self.until(i + 2, "*/")
            } else {
                i + c.len_utf8()
            };
        }
        i
    }

    /* ── HTML ── */

    fn html(&mut self) {
        use CodeTokenType as T;
        while !self.done() {
            if self.rest().starts_with("<!--") {
                let end = self.until(self.at + 4, "-->");
                self.take(T::Comment, end);
                continue;
            }
            if self.rest().starts_with("<!") {
                let end = self.until(self.at + 2, ">");
                self.take(T::Keyword, end);
                continue;
            }
            let rest = self.rest();
            let open = ["</", "<"].into_iter().find(|open| {
                rest.strip_prefix(open)
                    .is_some_and(|tail| starts_with_char(tail, char::is_alphabetic))
            });
            let Some(open) = open else {
                if let Some(len) = entity_len(rest) {
                    self.take(T::Constant, self.at + len);
                    continue;
                }
                let len = run(rest, |c| c != '<' && c != '&');
                if len > 0 {
                    self.take(T::Plain, self.at + len);
                } else {
                    self.step(T::Plain);
                }
                continue;
            };
            self.take(T::Plain, self.at + open.len());
            let len = run(self.rest(), |c| c.is_alphanumeric() || matches!(c, ':' | '.' | '_' | '-'));
            let name = &self.rest()[..len];
            self.take(T::Tag, self.at + len);
            let mut value = false;
            let mut closed = false;
            while let Some(c) = self.current() {
                if closed {
                    break;
                }
                if self.space() {
                    continue;
                }
                if c == '>' {
                    self.take(T::Plain, self.at + 1);
                    closed = true;
                } else if self.rest().starts_with("/>") {
                    self.take(T::Plain, self.at + 2);
                    break;
                } else if c == '<' {
                    break;
                } else if c == '"' || c == '\'' {
                    let end = self.quoted(self.at, if c == '"' { "\"" } else { "'" }, true, false);
                    self.take(T::String, end);
                    value = false;
                } else if c == '=' {
                    self.take(T::Plain, self.at + 1);
                    value = true;
                } else {
                    let excluded = if value { "\"'=<>`" } else { "\"'<>/=" };
                    let found = run(self.rest(), |c| !c.is_whitespace() && !excluded.contains(c));
                    if found == 0 {
                        self.step(T::Plain);
                    } else {
                        self.take(if value { T::String } else { T::Attribute }, self.at + found);
                    }
                    value = false;
                }
            }
            let script = name.eq_ignore_ascii_case("script");
            if closed && open == "<" && (script || name.eq_ignore_ascii_case("style")) {
                let closing = if script { "</script" } else { "</style" };
                let end = self
                    .rest()
                    .as_bytes()
                    .windows(closing.len())
                    .position(|window| window.eq_ignore_ascii_case(closing.as_bytes()))
                    .map_or(self.src.len(), |found| self.at + found);
                let mut inner = Scan {
                    src: &self.src[self.at..end],
                    base: self.base + self.at,
                    at: 0,
                    out: &mut *self.out,
                };
                if script {
                    inner.ts(false, false);
                } else {
                    inner.css();
                }
                self.at = end;
            }
        }
    }

    /* ── Rust ── */

    fn rust(&mut self) {
        use CodeTokenType as T;
        while let Some(c) = self.current() {
            let rest = self.rest();
            if rest.starts_with("//") {
                let end = self.line_end();
                self.take(T::Comment, end);
                continue;
            }
            if rest.starts_with("/*") {
                let mut depth = 1;
                let mut end = self.at + 2;
                while end < self.src.len() && depth > 0 {
                    if self.src[end..].starts_with("/*") {
                        depth += 1;
                        end += 2;
                    } else if self.src[end..].starts_with("*/") {
                        depth -= 1;
                        end += 2;
                    } else {
                        end += self.src[end..].chars().next().map_or(1, char::len_utf8);
                    }
                }
                self.take(T::Comment, end);
                continue;
            }
            // `r"…"`、`r#"…"#`、`br"…"`。
            let raw = rest.strip_prefix('b').unwrap_or(rest).strip_prefix('r');
            if let Some(raw) = raw {
                let hashes = run(raw, |c| c == '#');
                if raw[hashes..].starts_with('"') {
                    let body = self.src.len() - raw.len() + hashes + 1;
                    let closing = format!("\"{}", &raw[..hashes]);
                    let end = self.until(body, &closing);
                    self.take(T::String, end);
                    continue;
                }
            }
            if c == '"' || rest.starts_with("b\"") {
                let start = self.at + usize::from(c == 'b');
                let end = self.quoted(start, "\"", true, true);
                self.take(T::String, end);
                continue;
            }
            if let Some(len) = rust_char(rest) {
                self.take(T::String, self.at + len);
                continue;
            }
            if let Some(name) = rest.strip_prefix('\'') {
                let len = word_len(name);
                if len > 0 {
                    self.take(T::Type, self.at + 1 + len);
                    continue;
                }
            }
            if rest.starts_with("#[") || rest.starts_with("#![") {
                let mut depth = 0;
                let mut end = self.at + rest.find('[').expect("前缀里有 `[`");
                while let Some(c) = self.src[end..].chars().next() {
                    if c == '"' {
                        end = self.quoted(end, "\"", true, true);
                        continue;
                    }
                    if c == '[' {
                        depth += 1;
                    } else if c == ']' {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    end += c.len_utf8();
                }
                self.take(T::Attribute, end + 1);
                continue;
            }
            let name = word_len(rest);
            if name > 0 && rest[name..].starts_with('!') && !rest[name + 1..].starts_with('=') {
                self.take(T::Function, self.at + name + 1);
                continue;
            }
            let number = number_len(rest);
            if number > 0 {
                let tail = &rest[number..];
                let underscore = usize::from(tail.starts_with('_'));
                let suffix = "u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64"
                    .split(' ')
                    .find(|suffix| tail[underscore..].starts_with(suffix))
                    .map_or(0, |suffix| underscore + suffix.len());
                self.take(T::Number, self.at + number + suffix);
                continue;
            }
            if name == 0 {
                self.step(T::Plain);
                continue;
            }
            let word = &rest[..name];
            let before = self.before();
            let kind = if one_of(word, RUST_KEYWORDS) {
                T::Keyword
            } else if one_of(word, "true false None") {
                T::Constant
            } else if one_of(word, "bool char str u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64") {
                T::Type
            } else if self.next_char(self.at + name) == Some('(') {
                T::Function
            } else if before.ends_with('.') && !before.ends_with("..") {
                T::Property
            } else if screaming(word) {
                T::Constant
            } else if starts_with_char(word, char::is_uppercase) {
                T::Type
            } else {
                T::Plain
            };
            self.take(kind, self.at + name);
        }
    }

    /* ── Python ── */

    fn python(&mut self, in_brace: bool) {
        use CodeTokenType as T;
        let mut depth = 0i32;
        let mut after_class = false;
        while let Some(c) = self.current() {
            if self.space() {
                continue;
            }
            if c == '#' {
                let end = self.line_end();
                self.take(T::Comment, end);
                continue;
            }
            if let Some((prefix, quote)) = python_string(self.rest()) {
                let multiline = quote.len() == 3;
                let body = self.at + prefix.len();
                if !prefix.contains(['f', 'F']) {
                    let end = self.quoted(body, quote, multiline, true);
                    self.take(T::String, end);
                    continue;
                }
                let mut end = body + quote.len();
                while end < self.src.len() && !self.src[end..].starts_with(quote) {
                    let tail = &self.src[end..];
                    if !multiline && tail.starts_with('\n') {
                        break;
                    }
                    if tail.starts_with('\\') {
                        end += 1 + tail[1..].chars().next().map_or(1, char::len_utf8);
                    } else if tail.starts_with("{{") || tail.starts_with("}}") {
                        end += 2;
                    } else if tail.starts_with('{') {
                        self.take(T::String, end);
                        self.take(T::Plain, end + 1);
                        self.python(true);
                        if self.current() == Some('}') {
                            self.take(T::Plain, self.at + 1);
                        }
                        end = self.at;
                    } else {
                        end += tail.chars().next().map_or(1, char::len_utf8);
                    }
                }
                let end = if self.src.get(end..).is_some_and(|tail| tail.starts_with(quote)) {
                    end + quote.len()
                } else {
                    end
                };
                self.take(T::String, end);
                continue;
            }
            if c == '@' && self.line_start() {
                let len = word_len(&self.rest()[1..]);
                if len > 0 {
                    self.take(T::Function, self.at + 1 + len);
                    continue;
                }
            }
            let number = number_len(self.rest());
            if number > 0 {
                let imaginary = usize::from(self.src[self.at + number..].starts_with(['j', 'J']));
                self.take(T::Number, self.at + number + imaginary);
                continue;
            }
            let len = word_len(self.rest());
            if len > 0 {
                let word = &self.rest()[..len];
                let soft = (word == "match" || word == "case") && self.soft_keyword();
                let kind = if one_of(word, PY_KEYWORDS) || soft {
                    T::Keyword
                } else if one_of(word, "True False None") {
                    T::Constant
                } else if word == "self" || word == "cls" {
                    T::Variable
                } else if after_class {
                    T::Type
                } else if self.next_char(self.at + len) == Some('(') {
                    T::Function
                } else if self.before().ends_with('.') {
                    T::Property
                } else if starts_with_char(word, char::is_uppercase) {
                    T::Type
                } else {
                    T::Plain
                };
                after_class = word == "class";
                self.take(kind, self.at + len);
                continue;
            }
            if in_brace {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' => depth -= 1,
                    '}' => {
                        if depth <= 0 {
                            return;
                        }
                        depth -= 1;
                    }
                    _ => {}
                }
            }
            self.step(T::Plain);
        }
    }

    /// 行首的 `match` / `case`,且这一行(去掉注释)以 `:` 结尾。
    fn soft_keyword(&self) -> bool {
        let line = &self.src[self.at..self.line_end()];
        let line = line.split('#').next().unwrap_or(line);
        self.line_start() && line.trim_end().ends_with(':')
    }
}

const TS_KEYWORDS: &str = "abstract any as asserts async await break case catch class const continue debugger declare default delete do else enum export extends finally for from function get if implements import in infer instanceof interface is keyof let module namespace new of override private protected public readonly return satisfies set static super switch this throw try type typeof var void while with yield";
const BASH_KEYWORDS: &str = "if then else elif fi for while until do done case esac in function return exit local export readonly unset set source";
const RUST_KEYWORDS: &str = "as async await break const continue crate dyn else enum extern fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait type unsafe use where while";
const PY_KEYWORDS: &str = "and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield";

/// 正则字面量 `/…/flags` 的长度;同一行内没有闭合就不是。
fn regex_len(text: &str) -> Option<usize> {
    let mut chars = text.char_indices().skip(1).peekable();
    let mut class = false;
    let mut body = false;
    while let Some((i, c)) = chars.next() {
        match c {
            '\n' => return None,
            '\\' => {
                if chars.next().is_none_or(|(_, next)| next == '\n') {
                    return None;
                }
            }
            '[' => class = true,
            ']' if class => class = false,
            '/' if !class => {
                if !body {
                    return None;
                }
                let flags = run(&text[i + 1..], |c| c.is_ascii_lowercase());
                return Some(i + 1 + flags);
            }
            _ => {}
        }
        body = true;
    }
    None
}

/// `$名`、`${…}`、`$1 $@ $? $# $*` 的长度。
fn bash_variable(text: &str) -> usize {
    let Some(rest) = text.strip_prefix('$') else {
        return 0;
    };
    if let Some(braced) = rest.strip_prefix('{') {
        return braced.find('}').map_or(text.len(), |end| end + 3);
    }
    let len = word_len(rest);
    if len > 0 {
        return 1 + len;
    }
    let special = starts_with_char(rest, |c| c.is_ascii_digit() || "@?#*".contains(c));
    if special { 2 } else { 0 }
}

fn css_at(text: &str) -> Option<usize> {
    let name = text.strip_prefix('@')?;
    let len = run(name, |c| c.is_alphabetic() || c == '-');
    (len > 0).then_some(1 + len)
}

fn css_important(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('!')?.trim_start_matches([' ', '\t']);
    let word = rest.get(..9)?;
    if !word.eq_ignore_ascii_case("important")
        || starts_with_char(&rest[9..], |c| c.is_ascii_alphanumeric() || c == '_')
    {
        return None;
    }
    Some(text.len() - rest.len() + 9)
}

/// `-?[\p{L}_][\p{L}\p{N}_-]*`
fn css_name(text: &str) -> usize {
    let dash = usize::from(text.starts_with('-'));
    if !starts_with_char(&text[dash..], word_start) {
        return 0;
    }
    dash + run(&text[dash..], |c| word_part(c) || c == '-')
}

/// 选择器里的 `.类`、`#id`、`:伪类`、`::伪元素`、`[属性]`。
fn css_selector(text: &str) -> Option<usize> {
    if let Some(rest) = text.strip_prefix(['.', '#']) {
        let len = css_name(rest);
        return (len > 0).then_some(1 + len);
    }
    if let Some(rest) = text.strip_prefix(':') {
        let second = usize::from(rest.starts_with(':'));
        let len = run(&rest[second..], |c| c.is_alphabetic() || c == '-');
        return (len > 0).then_some(1 + second + len);
    }
    let rest = text.strip_prefix('[')?;
    let len = run(rest, |c| c != ']' && c != '\n');
    Some(1 + len + usize::from(rest[len..].starts_with(']')))
}

fn css_number(text: &str) -> Option<usize> {
    let ascii_digits = |text: &str| run(text, |c| c.is_ascii_digit());
    let mut len = usize::from(text.starts_with('-'));
    let whole = ascii_digits(&text[len..]);
    len += whole;
    let fraction = text[len..].strip_prefix('.').map_or(0, ascii_digits);
    if fraction > 0 {
        len += 1 + fraction;
    } else if whole == 0 {
        return None;
    }
    let rest = &text[len..];
    if rest.starts_with(['e', 'E']) {
        let sign = usize::from(rest[1..].starts_with(['+', '-']));
        let exponent = ascii_digits(&rest[1 + sign..]);
        if exponent > 0 {
            len += 1 + sign + exponent;
        }
    }
    let rest = &text[len..];
    let unit = ["px", "em", "rem", "%", "vh", "vw", "ch", "fr", "ms", "s", "deg"]
        .into_iter()
        .find(|unit| {
            rest.get(..unit.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(unit))
        });
    Some(len + unit.map_or(0, str::len))
}

/// `&name;`、`&#1;`、`&#x1f;`。
fn entity_len(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('&')?;
    let len = if let Some(number) = rest.strip_prefix("#x") {
        let digits = run(number, |c| c.is_ascii_hexdigit());
        (digits > 0).then_some(2 + digits)?
    } else if let Some(number) = rest.strip_prefix('#') {
        let digits = run(number, |c| c.is_ascii_digit());
        (digits > 0).then_some(1 + digits)?
    } else {
        let name = run(rest, char::is_alphanumeric);
        (name > 0).then_some(name)?
    };
    rest[len..].starts_with(';').then_some(len + 2)
}

/// 字符字面量 `'x'`、`'\n'`、`b'x'`。
fn rust_char(text: &str) -> Option<usize> {
    let rest = text.strip_prefix('b').unwrap_or(text).strip_prefix('\'')?;
    let mut chars = rest.chars();
    let body = match chars.next()? {
        '\\' => match chars.next()? {
            'x' if rest.get(2..4).is_some_and(|hex| hex.bytes().all(|b| b.is_ascii_hexdigit())) => 4,
            'u' if rest[2..].starts_with('{') => {
                let hex = run(&rest[3..], |c| c.is_ascii_hexdigit() || c == '_');
                if rest[3 + hex..].starts_with('}') { 4 + hex } else { 2 }
            }
            '\n' => return None,
            escaped => 1 + escaped.len_utf8(),
        },
        '\'' | '\n' => return None,
        c => c.len_utf8(),
    };
    rest[body..]
        .starts_with('\'')
        .then(|| text.len() - rest.len() + body + 1)
}

/// `SCREAMING_CASE`,至少两个字符。
fn screaming(word: &str) -> bool {
    let mut chars = word.chars();
    chars.next().is_some_and(char::is_uppercase)
        && word.chars().count() > 1
        && chars.all(|c| c.is_uppercase() || c.is_numeric() || c == '_')
}

/// 带前缀的字符串开头:(前缀, 引号)。
fn python_string(text: &str) -> Option<(&str, &'static str)> {
    let prefix = ["rb", "br", "fr", "rf", "r", "b", "f", "u", ""]
        .into_iter()
        .find_map(|prefix| {
            let head = text.get(..prefix.len())?;
            let rest = &text[prefix.len()..];
            (head.eq_ignore_ascii_case(prefix) && rest.starts_with(['"', '\''])).then_some(head)
        })?;
    let rest = &text[prefix.len()..];
    let quote = ["\"\"\"", "'''", "\"", "'"]
        .into_iter()
        .find(|quote| rest.starts_with(quote))?;
    Some((prefix, quote))
}
