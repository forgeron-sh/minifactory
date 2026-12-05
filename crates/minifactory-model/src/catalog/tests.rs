use super::*;

fn id_of(catalog: &Catalog, name: &str) -> String {
    match catalog.resolve(name) {
        Resolution::Known { model, .. } => model.id.clone(),
        Resolution::Unknown { warning } => panic!("{name} is unknown: {warning}"),
    }
}

#[test]
fn the_bundled_catalog_loads() {
    let catalog = Catalog::bundled().unwrap();
    assert!(!catalog.models().is_empty());
}

#[test]
fn an_alias_its_id_and_its_class_are_the_same_model() {
    let catalog = Catalog::bundled().unwrap();
    let by_alias = id_of(&catalog, "opus");
    assert_eq!(by_alias, "claude-opus-5-5");
    assert_eq!(id_of(&catalog, "claude-opus-5-5"), by_alias);
    assert_eq!(id_of(&catalog, "large"), by_alias);
    assert!(matches!(
        catalog.resolve("opus"),
        Resolution::Known { by: By::Alias, .. }
    ));
    assert!(matches!(
        catalog.resolve("large"),
        Resolution::Known { by: By::Class, .. }
    ));
}

#[test]
fn an_unknown_name_is_a_warning_not_a_refusal() {
    let catalog = Catalog::bundled().unwrap();
    match catalog.resolve("brand-new-model") {
        Resolution::Unknown { warning } => {
            assert!(warning.contains("brand-new-model"), "{warning}");
            assert!(!warning.contains('\n'));
        }
        Resolution::Known { .. } => panic!("must be unknown"),
    }
}

#[test]
fn a_model_added_as_one_row_resolves_with_no_code_change() {
    let text = r#"
[[model]]
id = "acme-1-2024"
provider = "acme"
aliases = ["acme"]
class = "small"
abilities = ["tools", "tools"]
"#;
    let catalog = Catalog::parse(text).unwrap();
    assert_eq!(id_of(&catalog, "acme"), "acme-1-2024");
    assert_eq!(id_of(&catalog, "small"), "acme-1-2024");
    assert_eq!(catalog.models()[0].abilities, vec![Ability::Tools]);
}

#[test]
fn a_duplicate_name_a_class_word_and_a_bad_row_are_refused_on_one_line() {
    let dup = "[[model]]\nid = \"a\"\nprovider = \"p\"\nclass = \"small\"\n[[model]]\nid = \"b\"\nprovider = \"p\"\naliases = [\"a\"]\nclass = \"small\"\n";
    let class_word =
        "[[model]]\nid = \"a\"\nprovider = \"p\"\naliases = [\"large\"]\nclass = \"small\"\n";
    let bad_class = "[[model]]\nid = \"a\"\nprovider = \"p\"\nclass = \"huge\"\n";
    let empty = "[[model]]\nid = \"\"\nprovider = \"p\"\nclass = \"small\"\n";
    for text in [dup, class_word, bad_class, empty] {
        let message = Catalog::parse(text).unwrap_err().to_string();
        assert!(!message.contains('\n'), "{message}");
    }
    assert!(
        Catalog::parse(dup)
            .unwrap_err()
            .to_string()
            .contains("a is used by a and b")
    );
}

#[test]
fn every_priced_model_is_in_the_catalog() {
    let catalog = Catalog::bundled().unwrap();
    let prices = crate::usage::BUNDLED_PRICES;
    for id in [
        "claude-fable-5-2",
        "claude-opus-5-5",
        "claude-sonnet-5-5",
        "claude-haiku-5-5",
    ] {
        assert!(prices.contains(id));
        id_of(&catalog, id);
    }
}
