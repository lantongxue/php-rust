use php_password_kdf::{encode, verify, Cost, Variant};

fn bytes(hex: &str) -> Vec<u8> {
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn compatible_with_libargon2_fixtures() {
    // Reference strings generated with libargon2 20190702, both v16 and v19.
    // Passwords and fixed salts in these fixtures are intentionally test data.
    let fixtures = include_str!("fixtures.tsv");
    let mut cases = 0;
    for line in fixtures.lines() {
        let f: Vec<_> = line.split('\t').collect();
        let (variant, other) = if f[0] == "1" {
            (Variant::I, Variant::Id)
        } else {
            (Variant::Id, Variant::I)
        };
        let password = bytes(f[6]);
        let salt = bytes(f[7]);
        let expected = f[8].as_bytes();
        assert!(verify(variant, &password, expected), "{line}");
        assert!(!verify(other, &password, expected));
        let mut wrong = password.clone();
        wrong.push(1);
        assert!(!verify(variant, &wrong, expected));
        if f[1] == "19" && f[2] == "32" {
            let cost = Cost {
                memory: f[3].parse().unwrap(),
                time: f[4].parse().unwrap(),
                lanes: f[5].parse().unwrap(),
            };
            assert_eq!(
                encode(variant, cost, &password, &salt).unwrap().as_bytes(),
                expected
            );
        }
        cases += 1;
    }
    assert_eq!(cases, 144);
}

#[test]
fn rejects_noncanonical_values_rejected_by_libargon2() {
    let encoded = "$argon2i$v=19$m=8,t=1,p=1$dGVzdC1hcmdvbjItc2FsdA$0H1IfNXO0nrJzlBobVC94ILIdBjiKLJh+rAYRJmEZUU";
    assert!(verify(Variant::I, b"", encoded.as_bytes()));
    for (from, to) in [
        ("m=8", "m=08"),
        ("t=1", "t=01"),
        ("p=1", "p=01"),
        ("v=19", "v=019"),
        ("m=8", "m=+8"),
        ("m=8,t=1,p=1", "t=1,m=8,p=1"),
        ("m=8", "m=4294967304"),
    ] {
        assert!(!verify(
            Variant::I,
            b"",
            encoded.replace(from, to).as_bytes()
        ));
    }
    assert!(!verify(Variant::I, b"", format!("{encoded}\n").as_bytes()));
    assert!(verify(
        Variant::I,
        b"",
        format!("{encoded}\0ignored").as_bytes()
    ));
}
