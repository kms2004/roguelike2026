#[link(name = "termios-bind", kind = "static")]
unsafe extern "C" {
    pub fn disable_canonical_mode();
}
