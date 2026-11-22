// Helper for the `[[native.mixin]]` row `force_compat_enum`: the exact
// translation of the same upstream redirect handlers for the enum form,
// `PackCompatibility.forVersion` and `isCompatible`'s source: the pack's
// compatibility is reported as compatible.
fn force_compat(value: crate::pack_screen::Compat) -> crate::pack_screen::Compat {
    crate::pack_screen::Compat::Compatible
}
