mod common;

use {
    common::{ecc_helpers::big_uint, secp256k1_helpers::*},
    hex::FromHex,
    rustcoin::{bitcoin::*, ecc::*},
};

#[test]
fn test_order() {
    let p = S256Curve::order() * S256Curve::g();
    assert!(p.is_infinity());
}

#[test]
fn test_public_point() {
    let points = vec![
        (
            big_uint("7", 10),
            "5cbdf0646e5db4eaa398f365f2ea7a0e3d419b7e0330e39ce92bddedcac4f9bc",
            "6aebca40ba255960a3178d6d861a54dba813d0b813fde7b5a5082628087264da",
        ),
        (
            big_uint("1485", 10),
            "c982196a7466fbbbb0e27a940b6af926c1a74d5ad07128c82824a11b5398afda",
            "7a91f9eae64438afb9ce6448a1c133db2d8fb9254e4546b6f001637d50901f55",
        ),
        (
            big_uint("100000000000000000000000000000000", 16),
            "8f68b9d2f63b5f339239c1ad981f162ee88c5678723ea3351b7b444c9ec4c0da",
            "662a9f2dba063986de1d90c2b6be215dbbea2cfe95510bfdf23cbf79501fff82",
        ),
        (
            big_uint(
                "1000000000000000000000000000000000000000000000000000000000000",
                16,
            ) + big_uint(&2u32.pow(31).to_string(), 10),
            "9577ff57c8234558f293df502ca4f09cbc65a6572c842b39b366f21717945116",
            "10b49c67fa9365ad7b90dab070be339a1daf9052373ec30ffae4f72d5e66d053",
        ),
    ];

    for (secret, x, y) in points {
        let p = point(x, y, 16);
        assert_eq!(&secret * S256Curve::g(), p);
    }
}

#[test]
fn test_verify() {
    let p = point(
        "887387e452b8eacc4acfde10d9aaf7f6d9a0f975aabb10d006e4da568744d06c",
        "61de6d95231cd89026e286df3b6ae4a894a3378e393e93a0f45b666329a0ae34",
        16,
    );

    let z = big_uint(
        "ec208baa0fc1c19f708a9ca96fdeff3ac3f230bb4a7ba4aede4942ad003c0f60",
        16,
    );
    let r = "ac8d1c87e51d0d441be8b3dd5b05c8795b48875dffe00b7ffcfac23010d3a395";
    let s = "68342ceff8935ededd102dd876ffd6ba72d6a427a3edb13d26eb0781cb423c4";

    assert!(p.verify(&z, signature(r, s, 16)));
}

#[test]
fn test_sign() {
    let pk = PrivateKey::new(random(&1_u8.into(), S256Curve::order())).unwrap();
    let z = random(
        &0_u8.into(),
        &big_uint(
            "10000000000000000000000000000000000000000000000000000000000000000",
            16,
        ),
    );
    let sig = pk.sign(&z);
    assert!(pk.point().verify(&z, sig))
}

#[test]
fn test_sec() {
    let c = big_uint(&999_u128.pow(3).to_string(), 10);
    let uncompressed = Vec::from_hex(
        "049d5ca49670cbe4c3bfa84c96a8c87df086c6ea6a24ba6b809c9de234496808d56fa15cc7f3d38cda98dee2419f415b7513dde1301f8643cd9245aea7f3f911f9",
    ).unwrap();
    let compressed =
        Vec::from_hex("039d5ca49670cbe4c3bfa84c96a8c87df086c6ea6a24ba6b809c9de234496808d5")
            .unwrap();
    let p = &c * S256Curve::g();
    assert_eq!(p.sec(false).unwrap(), uncompressed);
    assert_eq!(p.sec(true).unwrap(), compressed);

    let c = big_uint(&123.to_string(), 10);
    let uncompressed = Vec::from_hex(
        "04a598a8030da6d86c6bc7f2f5144ea549d28211ea58faa70ebf4c1e665c1fe9b5204b5d6f84822c307e4b4a7140737aec23fc63b65b35f86a10026dbd2d864e6b",
    ).unwrap();
    let compressed =
        Vec::from_hex("03a598a8030da6d86c6bc7f2f5144ea549d28211ea58faa70ebf4c1e665c1fe9b5")
            .unwrap();
    let p = &c * S256Curve::g();
    assert_eq!(p.sec(false).unwrap(), uncompressed);
    assert_eq!(p.sec(true).unwrap(), compressed);

    let c = big_uint(&42424242.to_string(), 10);
    let uncompressed = Vec::from_hex(
        "04aee2e7d843f7430097859e2bc603abcc3274ff8169c1a469fee0f20614066f8e21ec53f40efac47ac1c5211b2123527e0e9b57ede790c4da1e72c91fb7da54a3",
    ).unwrap();
    let compressed =
        Vec::from_hex("03aee2e7d843f7430097859e2bc603abcc3274ff8169c1a469fee0f20614066f8e")
            .unwrap();
    let p = &c * S256Curve::g();
    assert_eq!(p.sec(false).unwrap(), uncompressed);
    assert_eq!(p.sec(true).unwrap(), compressed);
}

#[test]
fn test_der() {
    let max_1 = big_uint(
        "10000000000000000000000000000000000000000000000000000000000000000",
        16,
    );
    let max_2 = big_uint(
        "8000000000000000000000000000000000000000000000000000000000000000",
        16,
    );
    let min = 0_u8.into();
    let tc = vec![
        (big_uint("1", 10), big_uint("2", 10)),
        (random(&min, &max_1), random(&min, &max_2)),
        (random(&min, &max_1), random(&min, &max_2)),
    ];

    for (ref r, ref s) in tc {
        let sig = Signature::new(r, s).unwrap();
        let der = sig.der();
        let sig2 = Signature::parse(&der).unwrap();
        assert_eq!(sig2.r(), r);
        assert_eq!(sig2.s(), s);
    }
}

#[test]
fn test_address() {
    let secret = big_uint(&888_u128.pow(3).to_string(), 10);
    let m_net = "148dY81A9BmdpMhvYEVznrM45kWN32vSCN";
    let t_net = "mieaqB68xDCtbUBYFoUNcmZNwk74xcBfTP";
    let p = &secret * S256Curve::g();
    assert_eq!(p.address(true, false).unwrap(), m_net);
    assert_eq!(p.address(true, true).unwrap(), t_net);

    let secret = big_uint(&321.to_string(), 10);
    let m_net = "1S6g2xBJSED7Qr9CYZib5f4PYVhHZiVfj";
    let t_net = "mfx3y63A7TfTtXKkv7Y6QzsPFY6QCBCXiP";
    let p = &secret * S256Curve::g();
    assert_eq!(p.address(false, false).unwrap(), m_net);
    assert_eq!(p.address(false, true).unwrap(), t_net);

    let secret = big_uint(&4242424242_u64.to_string(), 10);
    let m_net = "1226JSptcStqn4Yq9aAmNXdwdc2ixuH9nb";
    let t_net = "mgY3bVusRUL6ZB2Ss999CSrGVbdRwVpM8s";
    let p = &secret * S256Curve::g();
    assert_eq!(p.address(false, false).unwrap(), m_net);
    assert_eq!(p.address(false, true).unwrap(), t_net);
}

#[test]
fn test_wif() {
    let num1 = big_uint("2", 10).pow(256);
    let num2 = big_uint("2", 10).pow(199);
    let num3 = big_uint("2", 10).pow(201);

    let pk = PrivateKey::new(&num1 - &num2).unwrap();
    let expected = "L5oLkpV3aqBJ4BgssVAsax1iRa77G5CVYnv9adQ6Z87te7TyUdSC";
    assert_eq!(&pk.wif(true, false), expected);

    let pk = PrivateKey::new(&num1 - &num3).unwrap();
    let expected = "93XfLeifX7Jx7n7ELGMAf1SUR6f9kgQs8Xke8WStMwUtrDucMzn";
    assert_eq!(&pk.wif(false, true), expected);

    let pk = PrivateKey::new(big_uint(
        "0dba685b4511dbd3d368e5c4358a1277de9486447af7b3604a69b8d9d8b7889d",
        16,
    ))
    .unwrap();
    let expected = "5HvLFPDVgFZRK9cd4C5jcWki5Skz6fmKqi1GQJf5ZoMofid2Dty";
    assert_eq!(&pk.wif(false, false), expected);

    let pk = PrivateKey::new(big_uint(
        "1cca23de92fd1862fb5b76e5f4f50eb082165e5191e116c18ed1a6b24be6a53f",
        16,
    ))
    .unwrap();
    let expected = "cNYfWuhDpbNM1JWc3c6JTrtrFVxU4AGhUKgw5f93NP2QaBqmxKkg";
    assert_eq!(&pk.wif(true, true), expected);
}
