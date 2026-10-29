#[link(name = "termios-bind", kind = "static")]
unsafe extern "C" {
    pub fn disable_canonical_mode();
    pub fn enable_canonical_mode();
    // #[link_name = "ext_random"]
    fn ext_random() -> i16;
}

pub fn random() -> i16 {
    unsafe { ext_random() }
}
