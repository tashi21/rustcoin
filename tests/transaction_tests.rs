mod common;

use {hex::decode, rustcoin::bitcoin::*, std::io::Cursor};

#[test]
fn test_parse() {
    let raw = decode(
                "0100000001813f79011acb80925dfe69b3def355fe914bd1d96a3f5f71bf8303c6a989c7d1000000006b483045022100ed81ff192e75a3fd2304004dcadb746fa5e24c5031ccfcf21320b0277457c98f02207a986d955c6e0cb35d446a89d3f56100f4d7f67801c31967743a9c8e10615bed01210349fc4e631e3624a545de3f89f5d8684c7b8138bd94bdd531d2e213bf016b278afeffffff02a135ef01000000001976a914bc3b654dca7e56b04dca18f2566cdaf02e8d9ada88ac99c39800000000001976a9141c4bc762dd5423e332166702cb75f40df79fea1288ac19430600",
            )
            .unwrap();
    let mut cursor = Cursor::new(raw);

    let tx = Tx::parse(&mut cursor, false).unwrap();
    assert_eq!(tx.version(), 1);
    assert_eq!(tx.locktime(), 410393);
    assert_eq!(tx.fee().unwrap(), 40000);

    let want = decode("d1c789a9c60383bf715f3f6ad9d14b91fe55f3deb369fe5d9280cb1a01793f81").unwrap();
    assert_eq!(tx.inputs().len(), 1);
    assert_eq!(tx.inputs()[0].prev_index(), 0);
    assert_eq!(tx.inputs()[0].prev_tx_id().to_vec(), want);
    let want = decode("6b483045022100ed81ff192e75a3fd2304004dcadb746fa5e24c5031ccfcf21320b0277457c98f02207a986d955c6e0cb35d446a89d3f56100f4d7f67801c31967743a9c8e10615bed01210349fc4e631e3624a545de3f89f5d8684c7b8138bd94bdd531d2e213bf016b278a").unwrap();
    assert_eq!(tx.inputs()[0].script_sig().serialize(), want);
    assert_eq!(tx.inputs()[0].sequence(), 0xfffffffe);

    let want = 32454049;
    assert_eq!(tx.outputs().len(), 2);
    assert_eq!(tx.outputs()[0].amt(), want);
    let want = decode("1976a914bc3b654dca7e56b04dca18f2566cdaf02e8d9ada88ac").unwrap();
    assert_eq!(tx.outputs()[0].script_pubkey().serialize(), want);
    let want = 10011545;
    assert_eq!(tx.outputs()[1].amt(), want);
    let want = decode("1976a9141c4bc762dd5423e332166702cb75f40df79fea1288ac").unwrap();
    assert_eq!(tx.outputs()[1].script_pubkey().serialize(), want);
}
