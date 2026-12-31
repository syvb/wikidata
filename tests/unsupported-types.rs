//! Values with a type that isn't supported shouldn't prevent the rest of an entity from being
//! parsed.

use serde_json::{Value, json};
use wikidata::{ClaimValue, ClaimValueData, Entity, EntityError, Pid, Qid};

fn snak(datatype: &str, value_type: &str, value: Value) -> Value {
    json!({
        "snaktype": "value",
        "property": "P1",
        "datatype": datatype,
        "datavalue": { "type": value_type, "value": value },
    })
}

fn unsupported_snaks() -> [Value; 4] {
    [
        // new type of value
        snak("new-type", "new-type", json!({ "a": [1, 2] })),
        // new datatype that uses an existing type of value
        snak("new-type", "string", json!("abc")),
        // new types of IDs
        snak("new-type", "wikibase-entityid", json!({ "id": "X12" })),
        snak("new-type", "wikibase-entityid", json!({ "id": "L1-X2" })),
    ]
}

#[test]
fn unsupported_snaks_keep_json() {
    for snak in unsupported_snaks() {
        let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
        assert_eq!(data, ClaimValueData::Unsupported(snak));

        let serialized = serde_json::to_string(&data).unwrap();
        assert_eq!(
            serde_json::from_str::<ClaimValueData>(&serialized).unwrap(),
            data
        );
    }
}

#[test]
fn entity_with_unsupported_snaks() {
    let item = snak("wikibase-item", "wikibase-entityid", json!({ "id": "Q5" }));
    for unsupported in unsupported_snaks() {
        let claim = json!({
            "id": "Q1$1",
            "rank": "normal",
            "mainsnak": unsupported,
            "qualifiers": { "P2": [unsupported, item] },
            "qualifiers-order": ["P2"],
            "references": [{
                "hash": "abc",
                "snaks": { "P3": [unsupported, item] },
                "snaks-order": ["P3"],
            }],
        });
        let entity = Entity::from_json(json!({
            "id": "Q1",
            "type": "item",
            "claims": {
                "P1": [claim],
                "P31": [{ "id": "Q1$2", "rank": "normal", "mainsnak": item }],
            },
        }))
        .unwrap();

        let unsupported = ClaimValueData::Unsupported(unsupported);
        let item = ClaimValueData::Item(Qid(5));
        let (_, value) = entity.claim_by_id("Q1$1").unwrap();
        assert_eq!(value.data, unsupported);
        assert_eq!(
            value.qualifiers,
            [(Pid(2), unsupported.clone()), (Pid(2), item.clone())]
        );
        assert_eq!(
            value.references[0].claims,
            [(Pid(3), unsupported), (Pid(3), item)]
        );
        assert_eq!(entity.instances(), [Qid(5)]);

        assert_eq!(
            ClaimValue::get_prop_from_snak(claim, false).as_ref(),
            Some(value)
        );
    }
}

#[test]
fn malformed_values_are_still_errors() {
    for id in [
        "", "5", "é1", "q5", "Q", "Qé", "E", "Eé", "E1-S1", "L1-", "L1-é",
    ] {
        assert_eq!(
            ClaimValueData::parse_snak(snak("x", "wikibase-entityid", json!({ "id": id }))),
            Err(EntityError::BadId),
            "{id:?}"
        );
    }
    assert_eq!(
        ClaimValueData::parse_snak(snak("new-type", "string", json!(5))),
        Err(EntityError::ExpectedStringDatatype)
    );
    assert_eq!(
        ClaimValueData::parse_snak(json!({ "snaktype": "value", "datatype": "new-type" })),
        Err(EntityError::InvalidSnaktype)
    );
}
