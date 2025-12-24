mod common;

use std::io::Cursor;

use {hex::decode, rustcoin::bitcoin::*};

#[test]
fn test_parse() {
    let raw = decode(
        "6a47304402207899531a52d59a6de200179928ca900254a36b8dff8bb75f5f5d71b1cdc26125022008b422690b8461cb52c3cc30330b23d574351872b7c361e9aae3649071c1a7160121035d5c93d9ac96881f19ba1f686f15f009ded7c62efe85a872e6a19b43c15a2937",
    )
    .unwrap();

    let mut cursor = Cursor::new(raw);
    let script = Script::parse(&mut cursor).unwrap();

    let cmds = script.commands();

    let want_sig = decode(
        "304402207899531a52d59a6de200179928ca900254a36b8dff8bb75f5f5d71b1cdc26125022008b422690b8461cb52c3cc30330b23d574351872b7c361e9aae3649071c1a71601",
    )
    .unwrap();

    match &cmds[0] {
        Command::Element(data) => assert_eq!(data, &want_sig),
        _ => panic!("expected signature element"),
    }

    let want_pubkey =
        decode("035d5c93d9ac96881f19ba1f686f15f009ded7c62efe85a872e6a19b43c15a2937").unwrap();

    match &cmds[1] {
        Command::Element(data) => assert_eq!(data, &want_pubkey),
        _ => panic!("expected pubkey element"),
    }
}

#[test]
fn test_serialise() {
    let want = decode(
        "6a47304402207899531a52d59a6de200179928ca900254a36b8dff8bb75f5f5d71b1cdc26125022008b422690b8461cb52c3cc30330b23d574351872b7c361e9aae3649071c1a7160121035d5c93d9ac96881f19ba1f686f15f009ded7c62efe85a872e6a19b43c15a2937",
    )
    .unwrap();
    let mut cursor = Cursor::new(&want);
    let script = Script::parse(&mut cursor).unwrap();

    assert_eq!(script.serialize(), want);
}
