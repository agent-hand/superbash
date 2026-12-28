//! header `X-Superbash-Project` の値の判定（#43。契約草案 15 章）。

use superbash::mcp::exec::ProjectScope;

fn scope(values: &[&str]) -> ProjectScope {
    let v: Vec<&[u8]> = values.iter().map(|s| s.as_bytes()).collect();
    ProjectScope::from_header_values(&v)
}

#[test]
fn missing_header_is_missing() {
    assert_eq!(scope(&[]), ProjectScope::Missing);
    assert_eq!(ProjectScope::default(), ProjectScope::Missing);
    assert_eq!(scope(&[]).state(), "missing");
}

#[test]
fn valid_names_are_kept_as_is() {
    let long = "a".repeat(64);
    for name in ["a", "Proj-Name.1", "0abc", "a_b.c-d", long.as_str()] {
        assert_eq!(
            scope(&[name]),
            ProjectScope::Valid(name.to_string()),
            "{name}"
        );
        assert_eq!(scope(&[name]).state(), "valid");
    }
    // 大文字小文字を区別する（正規化しない）
    assert_ne!(scope(&["Proj"]), scope(&["proj"]));
}

#[test]
fn bad_values_are_invalid() {
    let long = "a".repeat(65);
    for name in [
        "",
        " a",
        "a ",
        ".a",
        "-a",
        "_a",
        "a/b",
        "a,b",
        "..",
        "a b",
        "a\tb",
        "名前",
        long.as_str(),
    ] {
        assert_eq!(scope(&[name]), ProjectScope::Invalid, "{name:?}");
        assert_eq!(scope(&[name]).state(), "invalid");
    }
    let non_utf8: &[u8] = &[b'a', 0xff];
    assert_eq!(
        ProjectScope::from_header_values(&[non_utf8]),
        ProjectScope::Invalid
    );
}

#[test]
fn more_than_one_header_is_invalid() {
    assert_eq!(scope(&["a", "a"]), ProjectScope::Invalid);
    assert_eq!(scope(&["a", "b"]), ProjectScope::Invalid);
}
