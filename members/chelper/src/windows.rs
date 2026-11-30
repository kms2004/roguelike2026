#[link(name = "windows-bind", kind = "static")]
unsafe extern "C" {
    pub fn disable_canonical_mode();
    pub fn enable_canonical_mode();
    pub fn handle_sigint();
}
