//! Exceptions are keyed by the exact HTML passed to Renderer, not the title,
//! installation ID or the pre-helper digest. Any edit requires fresh analysis.
use sha2::{Digest, Sha256};
use std::{collections::HashMap, sync::LazyLock};

const TABLE: &str = include_str!("../../../../../assets/catalogs/loop-reviews.tsv");
static REVIEWS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    TABLE
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some((fields.next()?, fields.next()?))
        })
        .collect()
});

pub(super) fn approved(html: &str, interaction: bool) -> Option<&'static str> {
    let hash = format!("{:x}", Sha256::digest(html.as_bytes()));
    let scope = *REVIEWS.get(hash.as_str())?;
    match (scope, interaction) {
        ("data", false) => Some("Tableaux locaux vérifiés"),
        ("nested", false) => Some("Matrices locales vérifiées"),
        ("dispatch", false) => Some("Fonctions locales vérifiées"),
        ("parameters", false) => Some("Paramètres locaux vérifiés"),
        ("local", false) => Some("Objets locaux vérifiés"),
        ("unused-listener", true) => Some("Écouteur jamais activé"),
        _ => None,
    }
}

#[test]
fn every_exception_has_a_unique_full_digest_and_review_evidence() {
    let mut count = 0;
    for line in TABLE.lines().filter(|l| !l.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 4);
        assert!(fields[0].len() == 64 && fields[0].bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(matches!(
            fields[1],
            "data" | "nested" | "dispatch" | "parameters" | "local" | "unused-listener"
        ));
        assert!(!fields[2].is_empty() && !fields[3].is_empty());
        count += 1;
    }
    assert_eq!(REVIEWS.len(), count);
    assert_eq!(
        approved(
            "<title>Static Pack</title><script>window[key]</script>",
            true
        ),
        None
    );
}
