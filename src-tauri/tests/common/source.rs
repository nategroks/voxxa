//! Reads a source file as text, for what no test can call: a command needs the whole app.

/// The code lines of a source file: no comment lines.
pub fn code(src: &str) -> String {
    (src.lines())
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of `fn name(` up to the next top-level item.
pub fn function<'a>(src: &'a str, name: &str) -> &'a str {
    let start = src.find(&format!("fn {name}(")).unwrap();
    let rest = &src[start..];
    &rest[..rest.find("\n}").unwrap()]
}
