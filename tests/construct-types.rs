//! `#[non_exhaustive]` structs can't be built with struct literals outside of this crate, so make
//! sure that there is still a way to build them.

use wikidata::*;

#[test]
fn build_claim_value() {
    let mut reference = ReferenceGroup::default();
    reference.hash = "abc".to_string();
    reference.claims = vec![(Pid(248), ClaimValueData::Item(Qid(36578)))];

    let mut claim = ClaimValue::default();
    claim.data = ClaimValueData::Item(Qid(5));
    claim.references = vec![reference];

    assert_eq!(claim.rank, Rank::Normal);
    assert_eq!(
        claim.references[0].pid_claims(Pid(248)).next(),
        Some(&ClaimValueData::Item(Qid(36578)))
    );
}

#[test]
fn build_sitelink_value() {
    let mut sitelink = SitelinkValue::default();
    sitelink.title = "Douglas Adams".to_string();
    assert_eq!(sitelink.url, None);
}
