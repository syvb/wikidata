//! Malformed input should be reported as an error (or as `None`), and never cause a panic.

use serde_json::{Value, json};
use wikidata::{ClaimValue, ClaimValueData, Entity, EntityError, Pid, Qid};

fn time_snak(time: &str) -> Value {
    json!({
        "snaktype": "value",
        "property": "P569",
        "datatype": "time",
        "datavalue": {
            "type": "time",
            "value": { "time": time, "precision": 11 },
        },
    })
}

fn item_snak() -> Value {
    json!({
        "snaktype": "value",
        "property": "P31",
        "datatype": "wikibase-item",
        "datavalue": {
            "type": "wikibase-entityid",
            "value": { "id": "Q5" },
        },
    })
}

fn claim() -> Value {
    json!({
        "id": "Q42$F078E5B3-F9A8-480E-B7AC-D97778CBBEF9",
        "rank": "normal",
        "mainsnak": item_snak(),
    })
}

#[test]
fn time_with_multibyte_first_char() {
    // U+2212 MINUS SIGN instead of an ASCII hyphen
    for time in ["\u{2212}2001-12-31T00:00:00Z", "é", "🎉2001"] {
        assert_eq!(
            ClaimValueData::parse_snak(time_snak(time)),
            Ok(ClaimValueData::UnknownValue),
            "{time:?}"
        );
    }
}

#[test]
fn time_without_sign() {
    for time in ["2001-12-31T00:00:00Z", "2001", "x2001-12-31T00:00:00Z", " "] {
        assert_eq!(
            ClaimValueData::parse_snak(time_snak(time)),
            Ok(ClaimValueData::UnknownValue),
            "{time:?}"
        );
    }
}

#[test]
fn time_with_malformed_seconds() {
    for time in [
        "+2001-12-31T00:00:",
        "+2001-12-31T00:00:0",
        "+2001-12-31T00:00:é",
        "+2001-12-31T00:00:0é",
    ] {
        assert_eq!(
            ClaimValueData::parse_snak(time_snak(time)),
            Ok(ClaimValueData::UnknownValue),
            "{time:?}"
        );
    }
}

#[test]
fn time_with_malformed_precision() {
    let snak_with_precision = |precision: &Value| {
        let mut snak = time_snak("+2001-12-31T00:00:00Z");
        snak["datavalue"]["value"]["precision"] = precision.clone();
        ClaimValueData::parse_snak(snak)
    };

    for bad in [
        json!(-5),
        json!(256),
        json!(11.7),
        json!("NaN"),
        json!(null),
    ] {
        assert_eq!(
            snak_with_precision(&bad),
            Err(EntityError::InvalidPrecision),
            "{bad}"
        );
    }
    for good in 0..=14 {
        assert!(
            matches!(
                snak_with_precision(&json!(good)),
                Ok(ClaimValueData::DateTime { precision, .. }) if precision == good
            ),
            "{good}"
        );
    }
}

#[test]
fn entity_with_malformed_time() {
    let mut claim = claim();
    claim["mainsnak"] = time_snak("+2001-12-31T00:00:0");
    let entity = Entity::from_json(json!({
        "id": "Q42",
        "type": "item",
        "claims": { "P569": [claim] },
    }))
    .unwrap();
    assert_eq!(entity.claims[0].1.data, ClaimValueData::UnknownValue);
}

#[test]
fn claim_with_reference_missing_snaks() {
    let mut claim = claim();
    claim["references"] = json!([{ "hash": "abc" }]);
    assert_eq!(ClaimValue::get_prop_from_snak(claim, false), None);
}

#[test]
fn claim_with_malformed_reference_pid() {
    for pid in ["", "é", "P", "Pé"] {
        let mut claim = claim();
        claim["references"] = json!([{ "hash": "abc", "snaks": { pid: [item_snak()] } }]);
        assert_eq!(
            ClaimValue::get_prop_from_snak(claim, false),
            None,
            "{pid:?}"
        );
    }
}

#[test]
fn claim_with_malformed_qualifier_pid() {
    for pid in ["", "é", "P", "Pé"] {
        let mut claim = claim();
        claim["qualifiers"] = json!({ pid: [item_snak()] });
        assert_eq!(
            ClaimValue::get_prop_from_snak(claim, false),
            None,
            "{pid:?}"
        );
    }

    let mut claim = claim();
    claim["qualifiers"] = json!({ "P31": [item_snak()] });
    assert_eq!(
        ClaimValue::get_prop_from_snak(claim, false)
            .unwrap()
            .qualifiers,
        [(Pid(31), ClaimValueData::Item(Qid(5)))]
    );
}
