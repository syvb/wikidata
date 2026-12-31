use wikidata::*;

#[test]
fn simple_item() {
    let j: serde_json::Value =
        serde_json::from_str(include_str!("../items/Q106975887.json")).unwrap();
    Entity::from_json(j).unwrap();
}

#[test]
fn douglas_adams() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let e = Entity::from_json(j).unwrap();
    assert_eq!(e.id, WikiId::EntityId(Qid(42)));
}

#[test]
fn universe() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q1.json")).unwrap();
    Entity::from_json(j).unwrap();
}

#[test]
fn word() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q31928.json")).unwrap();
    Entity::from_json(j).unwrap();
}

#[test]
fn mount_everest() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q513.json")).unwrap();
    Entity::from_json(j).unwrap();
}

#[test]
fn portugal() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q45.json")).unwrap();
    Entity::from_json(j).unwrap();
}

#[test]
fn sitelink_urls() {
    let j: serde_json::Value = serde_json::from_str(include_str!("../items/Q42.json")).unwrap();
    let e = Entity::from_json(j).unwrap();
    let enwiki = &e.sitelinks[&SiteName("enwiki".to_string())];
    assert_eq!(
        enwiki.url.as_deref(),
        Some("https://en.wikipedia.org/wiki/Douglas_Adams")
    );
}

#[test]
fn sitelink_without_url() {
    // the URL is optional
    let e = Entity::from_json(serde_json::json!({
        "id": "Q42",
        "type": "item",
        "claims": {},
        "sitelinks": {
            "enwiki": { "site": "enwiki", "title": "Douglas Adams", "badges": [] },
            "dewiki": { "site": "dewiki", "title": "Douglas Adams", "badges": [], "url": null },
        },
    }))
    .unwrap();
    assert_eq!(e.sitelinks.len(), 2);
    assert!(e.sitelinks.values().all(|sitelink| sitelink.url.is_none()));
}
