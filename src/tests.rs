use toml::Value;

fn manifest() -> Value {
    toml::from_str(include_str!("../horizon-mod.toml")).expect("horizon-mod.toml parses")
}

/// The two mixin rows land on the engine's spelling of `isCompatible()`,
/// `pack_for`'s two compatibility computations, as `MODIFY_EXPRESSION_VALUE`.
#[test]
fn mixin_rows_target_the_compatibility_computations() {
    let m = manifest();
    let rows = m["native"]["mixin"].as_array().expect("mixin rows");
    assert_eq!(rows.len(), 2, "exactly the two redirects");
    for row in rows {
        assert_eq!(row["target"].as_str(), Some("horizon_client_render::packs::pack_for"));
        assert_eq!(row["kind"].as_str(), Some("MODIFY_EXPRESSION_VALUE"));
        assert_eq!(row["ordinal"].as_integer(), Some(0));
        assert_eq!(row["require"].as_integer(), Some(1));
    }
    assert_eq!(rows[0]["id"].as_str(), Some("force_compatible"));
    assert_eq!(rows[0]["selector"].as_str(), Some("compatible"));
    assert_eq!(rows[1]["id"].as_str(), Some("force_compat_enum"));
    assert_eq!(rows[1]["selector"].as_str(), Some("compatibility_for"));
}

/// The reviewers' point 1: no `[[native.module]]` row; the redirects go
/// through `[[native.mixin]]` rows instead.
#[test]
fn no_native_module_row() {
    let m = manifest();
    assert!(
        m["native"].as_table().map_or(true, |t| !t.contains_key("module")),
        "the [[native.module]] row is removed"
    );
}

/// The helpers are the exact translation of the upstream redirect
/// handlers: take the original value, return compatible.
#[test]
fn helpers_force_compatible() {
    let b = include_str!("mixin/pack_for_compatible.rs");
    assert!(b.contains("fn force_compatible(value: bool) -> bool {"));
    assert!(b.matches("fn ").count() == 1, "exactly one helper fn");
    assert!(b.trim_end().ends_with("}"), "helper file shape");
    assert!(b.contains("true"), "redirect returns true");
    let e = include_str!("mixin/pack_for_compat.rs");
    assert!(e.matches("fn ").count() == 1, "exactly one helper fn");
    assert!(e.contains("fn force_compat(value: crate::pack_screen::Compat) -> crate::pack_screen::Compat {"));
    assert!(e.contains("crate::pack_screen::Compat::Compatible"));
}
