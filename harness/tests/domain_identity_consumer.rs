use sens::{
    fasl_decode_program, fasl_encode_program, parse_binary_source_words, wire_decode_program,
    wire_encode_program, Bit1, Bit2, Bit3, Bit4, Bit5, Bit6, Bit7, Bit8, Bit9,
    BinarySourceWord, CoreDomainIdentity, DomainIdentity, Exactness, Expr, ExprKind,
    PredicateBit, Racana2, Bija3, CoreD4, CoreD5, CoreD6, SoundD7, CoreD8, CoreD9,
    Span, Value,
};
use std::collections::HashSet;
use std::rc::Rc;

fn source_words_with_payload_one() -> [BinarySourceWord; 9] {
    [
        BinarySourceWord::W1(Bit1::new(1).unwrap()),
        BinarySourceWord::W2(Bit2::new(1).unwrap()),
        BinarySourceWord::W3(Bit3::new(1).unwrap()),
        BinarySourceWord::W4(Bit4::new(1).unwrap()),
        BinarySourceWord::W5(Bit5::new(1).unwrap()),
        BinarySourceWord::W6(Bit6::new(1).unwrap()),
        BinarySourceWord::W7(Bit7::new(1).unwrap()),
        BinarySourceWord::W8(Bit8::new(1).unwrap()),
        BinarySourceWord::W9(Bit9::new(1).unwrap()),
    ]
}

fn expression(identity: DomainIdentity) -> Expr {
    Expr {
        kind: ExprKind::DomainIdentity(identity),
        span: Span { start: 0, end: 0 },
    }
}

#[test]
fn exact_d1_d9_identity_keeps_width_and_payload() {
    let identities: Vec<_> = source_words_with_payload_one()
        .into_iter()
        .map(BinarySourceWord::domain_identity)
        .collect();

    assert_eq!(identities.len(), 9);
    for (index, identity) in identities.iter().enumerate() {
        assert_eq!(identity.width(), index + 1, "domain D{} width", index + 1);
        assert_eq!(identity.packed_bits(), 1, "domain D{} payload", index + 1);
    }

    let d9_values = [0u16, 1, 255, 256, 257, 511];
    for raw in d9_values {
        let source = BinarySourceWord::W9(Bit9::new(raw).unwrap());
        let identity = source.domain_identity();
        assert_eq!(identity.width(), 9);
        assert_eq!(identity.packed_bits(), raw);
        assert_eq!(identity.source_word(), source);
    }
}

#[test]
fn equal_payloads_in_different_domains_never_collapse_in_equality_or_hashing() {
    let identities: Vec<_> = source_words_with_payload_one()
        .into_iter()
        .map(BinarySourceWord::domain_identity)
        .collect();
    let unique: HashSet<_> = identities.iter().copied().collect();

    assert_eq!(unique.len(), 9, "width is part of exact domain identity");
    for left in 0..identities.len() {
        for right in (left + 1)..identities.len() {
            assert_ne!(identities[left], identities[right]);
            assert_ne!(
                Value::DomainIdentity(identities[left]),
                Value::DomainIdentity(identities[right])
            );
        }
    }
}

#[test]
fn visible_binary_reader_preserves_domain_qualification_without_surface_lookup() {
    let source = "1 01 001 0001 00001 000001 0000001 00000001 000000001";
    let tokens = parse_binary_source_words(source).expect("exact D1-D9 source words");
    assert_eq!(tokens.len(), 9);

    for (index, token) in tokens.iter().enumerate() {
        let identity = token.word.domain_identity();
        assert_eq!(identity.width(), index + 1);
        assert_eq!(identity.packed_bits(), 1);
    }

    assert!(parse_binary_source_words("0000000000").is_err());
    assert!(parse_binary_source_words("0000000x").is_err());
}

#[test]
fn first_class_value_and_ast_round_trip_through_fasl_and_wire() {
    let identities = [
        BinarySourceWord::W1(Bit1::new(1).unwrap()).domain_identity(),
        BinarySourceWord::W2(Bit2::new(2).unwrap()).domain_identity(),
        BinarySourceWord::W3(Bit3::new(5).unwrap()).domain_identity(),
        BinarySourceWord::W4(Bit4::new(10).unwrap()).domain_identity(),
        BinarySourceWord::W5(Bit5::new(21).unwrap()).domain_identity(),
        BinarySourceWord::W6(Bit6::new(42).unwrap()).domain_identity(),
        BinarySourceWord::W7(Bit7::new(85).unwrap()).domain_identity(),
        BinarySourceWord::W8(Bit8::new(170).unwrap()).domain_identity(),
        BinarySourceWord::W9(Bit9::new(341).unwrap()).domain_identity(),
    ];

    for identity in identities {
        let source_value = Value::DomainIdentity(identity);
        assert_eq!(source_value.as_domain_identity(), Some(identity));
        assert_ne!(source_value.as_sens8(), Some(sens::Sens8::from_packed_byte(1)));

        // A domain identity remains ordinary first-class data inside a Pair.
        let stored = Value::Pair(Rc::new(source_value.clone()), Rc::new(Value::Nil));
        match stored {
            Value::Pair(car, cdr) => {
                assert_eq!(car.as_domain_identity(), Some(identity));
                assert!(matches!(*cdr, Value::Nil));
            }
            other => panic!("expected stored domain value, got {other:?}"),
        }

        let program = vec![expression(identity)];
        let fasl = fasl_encode_program(&program, &[0x5a; 32]);
        let (fasl_decoded, source_hash) = fasl_decode_program(&fasl).expect("FASL decode");
        assert_eq!(source_hash, [0x5a; 32]);
        assert_eq!(fasl_decoded, program);

        let wire = wire_encode_program(&program);
        assert_eq!(wire_decode_program(&wire).expect("wire decode"), program);
    }

    assert_eq!(
        Value::DomainIdentity(BinarySourceWord::W1(Bit1::new(1).unwrap()).domain_identity()),
        Value::predicate_bit(true)
    );
    assert_eq!(
        Value::Number(1.0, Exactness::Exact).as_domain_identity(),
        None
    );
}

#[test]
fn callability_is_an_explicit_projection_not_a_consequence_of_identity() {
    let unavailable = [
        BinarySourceWord::W1(Bit1::new(1).unwrap()),
        BinarySourceWord::W2(Bit2::new(1).unwrap()),
        BinarySourceWord::W7(Bit7::new(1).unwrap()),
        BinarySourceWord::W8(Bit8::new(1).unwrap()),
        BinarySourceWord::W9(Bit9::new(1).unwrap()),
    ];
    for source in unavailable {
        assert!(source.domain_identity().core_operation().is_none());
    }

    for source in [
        BinarySourceWord::W3(Bit3::new(1).unwrap()),
        BinarySourceWord::W4(Bit4::new(1).unwrap()),
        BinarySourceWord::W5(Bit5::new(1).unwrap()),
    ] {
        assert!(source.domain_identity().core_operation().is_some());
    }

    for raw in 0..64 {
        let identity = BinarySourceWord::W6(Bit6::new(raw).unwrap()).domain_identity();
        let admitted = matches!(identity.core_operation(), Some(CoreDomainIdentity::D6(_)));
        assert_eq!(admitted, raw == 0b001110 || raw == 0b001111, "D6:{raw:06b}");
    }
}
