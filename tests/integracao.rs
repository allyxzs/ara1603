use ara1603::nucleo;
use ara1603::web::PAGE;

#[test]
fn classification_boundaries() {
    assert_eq!(nucleo::classify(2.9), "acidic");
    assert_eq!(nucleo::classify(7.0), "near neutral");
    assert_eq!(nucleo::classify(7.4), "near neutral");
    assert_eq!(nucleo::classify(12.6), "basic");
}

#[test]
fn hydrogen_concentration() {
    assert!((nucleo::hydrogen_mol_per_l(7.0) - 1e-7).abs() < 1e-12);
    assert!((nucleo::hydrogen_mol_per_l(3.0) - 1e-3).abs() < 1e-9);
    let r = nucleo::analyze(3.5).unwrap();
    assert_eq!(r.nearest_en, "orange juice");
    assert!(r.times_more_acidic_than_neutral > 3000.0);
}

#[test]
fn indicator_colors_and_range() {
    assert_eq!(nucleo::indicator_color(0.0), "#dc2626");
    assert_eq!(nucleo::indicator_color(7.0), "#34d399");
    assert!(nucleo::analyze(20.0).is_err());
    assert!(nucleo::analyze(-2.0).is_err());
    assert_eq!(nucleo::SUBSTANCES.len(), 16);
}

#[test]
fn trilingual_page_and_readmes() {
    for s in ["\"en\":{", "\"pt\":{", "\"es\":{", "data-lang=\"en\"",
              "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara1603-lang"] {
        assert!(PAGE.contains(s), "missing {s}");
    }
    for key in ["title", "subtitle", "hero", "note", "run", "demo", "input", "result", "waiting"] {
        assert_eq!(PAGE.matches(&format!("\"{key}\":")).count(), 3, "key {key}");
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(en.contains("assets/demo.gif"));
    for f in ["README.pt-BR.md", "README.es.md"] {
        assert!(std::fs::read_to_string(f).unwrap().contains("README.md"), "{f}");
    }
}
