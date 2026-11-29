use obfus::obfstr;

#[test]
fn obfstr_roundtrip() {
    let str = obfstr!("Hello, World!");
    assert_eq!(&*str, "Hello, World!");
}

#[test]
fn obfstr_empty() {
    let str = obfstr!("");
    assert_eq!(&*str, "");
}

#[test]
fn obfstr_unicode() {
    let str = obfstr!("Привет, мир! 🦀");
    assert_eq!(&*str, "Привет, мир! 🦀");
}

#[test]
fn obfstr_long() {
    let str = obfstr!("this string is definitely longer than one 8-byte block");
    assert_eq!(
        &*str,
        "this string is definitely longer than one 8-byte block"
    );
}
