use obfus::obfstr;

#[test]
fn test_roundtrip() {
    let value = obfstr!("Hello, World!");
    assert_eq!(&*value, "Hello, World!");
}

#[test]
fn test_empty() {
    let value = obfstr!("");
    assert_eq!(&*value, "");
}

#[test]
fn test_unicode() {
    let value = obfstr!("Привет, мир! 🦀");
    assert_eq!(&*value, "Привет, мир! 🦀");
}

#[test]
fn test_long() {
    let value = obfstr!("this string is definitely longer than one 8-byte block");
    assert_eq!(
        &*value,
        "this string is definitely longer than one 8-byte block"
    );
}
