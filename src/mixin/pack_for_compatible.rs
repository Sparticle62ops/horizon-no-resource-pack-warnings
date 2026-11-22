// Helper for the `[[native.mixin]]` row `force_compatible`: the exact
// translation of upstream PackEntryMixin/OptionsMixin redirect handlers
// (`return true`); the original value is taken, the call site sees a
// compatible pack.
fn force_compatible(value: bool) -> bool {
    true
}
