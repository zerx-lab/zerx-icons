use super::*;

/// 非 `plain` 的 token。
fn marked<'a>(code: &'a str, language: &str) -> Vec<(CodeTokenType, &'a str)> {
    let tokens = tokenize(code, Some(language));
    let joined: String = tokens.iter().map(|t| &code[t.range.clone()]).collect();
    assert_eq!(joined, code);
    tokens
        .into_iter()
        .filter(|t| t.kind != CodeTokenType::Plain)
        .map(|t| (t.kind, &code[t.range]))
        .collect()
}

/// craft.md H13:各目标用同一组向量。
#[test]
fn the_shared_vectors_tokenize_alike() {
    use CodeTokenType::*;
    assert_eq!(
        marked("const a = fn(1) // x", "ts"),
        [
            (Keyword, "const"),
            (Function, "fn"),
            (Number, "1"),
            (Comment, "// x")
        ]
    );
    assert_eq!(
        marked(r#"{"a": true}"#, "json"),
        [(Property, r#""a""#), (Constant, "true")]
    );
    assert_eq!(
        marked(r#"git commit -m "fix $x" # ok"#, "sh"),
        [
            (Function, "git"),
            (Constant, "-m"),
            (String, r#""fix "#),
            (Variable, "$x"),
            (String, "\""),
            (Comment, "# ok")
        ]
    );
    assert_eq!(
        marked(".a { color: var(--x); }", "css"),
        [
            (Attribute, ".a"),
            (Property, "color"),
            (Function, "var"),
            (Variable, "--x")
        ]
    );
    assert_eq!(
        marked(r#"<a href="/">x</a>"#, "html"),
        [
            (Tag, "a"),
            (Attribute, "href"),
            (String, r#""/""#),
            (Tag, "a")
        ]
    );
    assert_eq!(
        marked("let v = vec![1u8];", "rs"),
        [(Keyword, "let"), (Function, "vec!"), (Number, "1u8")]
    );
    assert_eq!(
        marked("def f(x): return None", "py"),
        [
            (Keyword, "def"),
            (Function, "f"),
            (Keyword, "return"),
            (Constant, "None")
        ]
    );
}
