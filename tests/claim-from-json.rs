// test parsing various snaks

use wikidata::*;

#[test]
fn id_snak() {
    let j: serde_json::Value =
        serde_json::from_str(include_str!("../items/Q106975887.json")).unwrap();
    let snak = &j["entities"]["Q106975887"]["claims"]["P31"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(data, ClaimValueData::Item(Qid(5)));

    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q1.json")).unwrap();
    let snak = &j["entities"]["Q1"]["claims"]["P793"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(data, ClaimValueData::Item(Qid(323)));
}

#[test]
fn commons_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let snak = &j["entities"]["Q42"]["claims"]["P18"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(
        data,
        ClaimValueData::CommonsMedia("Douglas adams portrait cropped.jpg".to_string())
    );
}

#[test]
fn quantity_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let snak = &j["entities"]["Q42"]["claims"]["P2048"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(
        data,
        ClaimValueData::Quantity {
            amount: 1.96,
            lower_bound: None,
            upper_bound: None,
            unit: Some(Qid(11573))
        }
    );
}

#[test]
fn external_id_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let snak = &j["entities"]["Q42"]["claims"]["P213"][0]["mainsnak"];
    println!("{snak:?}");

    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(
        data,
        ClaimValueData::ExternalID("0000 0000 8045 6315".to_string())
    );
}

#[test]
fn coordinates_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q513.json")).unwrap();
    let snak = &j["entities"]["Q513"]["claims"]["P625"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(
        data,
        ClaimValueData::GlobeCoordinate {
            lat: 27.988055555556,
            lon: 86.925277777778,
            precision: 0.00027777777777778,
            globe: Qid(2)
        }
    );
}

#[test]
fn mono_text_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let snak = &j["entities"]["Q42"]["claims"]["P1477"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(
        data,
        ClaimValueData::MonolingualText(Text {
            text: "Douglas Noël Adams".to_string(),
            lang: Lang("en".to_string())
        })
    );
}

#[test]
fn date_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let snak = &j["entities"]["Q42"]["claims"]["P569"][0]["mainsnak"];
    println! {"{snak:?}"};
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(
        &format!("{data:?}"),
        "DateTime { date_time: 1952-03-11T00:00:00Z, precision: 11 }",
    );
}

#[test]
fn lexeme_snak() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q31928.json")).unwrap();
    let snak = &j["entities"]["Q31928"]["claims"]["P6254"][0]["mainsnak"];
    println!("{snak:?}");
    let data = ClaimValueData::parse_snak(snak.clone()).unwrap();
    assert_eq!(data, ClaimValueData::Lexeme(Lid(361)));
}

#[test]
fn entity_schema_snak() {
    // copied from Q5
    let snak: serde_json::Value = serde_json::from_str(
        r#"{"snaktype":"value","property":"P12861","hash":"34b7d4958b851bb01512a33910006bf24d0f5a0b","datavalue":{"value":{"id":"E10","entity-type":"entity-schema"},"type":"wikibase-entityid"},"datatype":"entity-schema"}"#,
    )
    .unwrap();

    let data = ClaimValueData::parse_snak(snak).unwrap();
    assert_eq!(data, ClaimValueData::EntitySchema(Eid(10)));
}

#[test]
fn string_snak_without_datatype() {
    // Exact reference snak copied verbatim from Q5959 in Wikidata dump
    let snak: serde_json::Value = serde_json::from_str(
        r#"{"snaktype":"value","property":"P1273","datavalue":{"value":"a10944801","type":"string"}}"#,
    )
    .unwrap();

    let data = ClaimValueData::parse_snak(snak).unwrap();
    assert_eq!(data, ClaimValueData::UnknownString("a10944801".to_string()));
}

#[test]
fn get_prop_from_snak_matches_entity_parsing() {
    let items = [
        include_str!("../items/Q1.json"),
        include_str!("../items/Q106975887.json"),
        include_str!("../items/Q31928.json"),
        include_str!("../items/Q42.json"),
        include_str!("../items/Q45.json"),
        include_str!("../items/Q513.json"),
    ];
    // get_prop_from_snak doesn't use the order from snaks-order and qualifiers-order
    fn sort_by_pid(mut claim: ClaimValue) -> ClaimValue {
        claim.qualifiers.sort_by_key(|(pid, _)| *pid);
        for group in &mut claim.references {
            group.claims.sort_by_key(|(pid, _)| *pid);
        }
        claim
    }

    let mut with_references = 0;
    for item in items {
        let j: serde_json::Value = serde_json::from_str(item).unwrap();
        let entity = Entity::from_json(j.clone()).unwrap();
        let (_, raw_entity) = j["entities"].as_object().unwrap().iter().next().unwrap();
        let claims = raw_entity["claims"].as_object().unwrap();
        for claim in claims.values().flat_map(|c| c.as_array().unwrap()) {
            let id = claim["id"].as_str().unwrap();
            let (_, expected) = entity.claim_by_id(id).unwrap();
            let parsed = ClaimValue::get_prop_from_snak(claim.clone(), false);
            if expected.rank == Rank::Deprecated {
                assert_eq!(parsed, None, "{id}");
            } else {
                let parsed = parsed.unwrap_or_else(|| panic!("{id} should parse"));
                with_references += usize::from(!parsed.references.is_empty());
                assert_eq!(sort_by_pid(parsed), sort_by_pid(expected.clone()), "{id}");
            }
        }
    }
    assert!(with_references > 0);
}
