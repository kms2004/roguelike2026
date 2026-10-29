#[link(name = "general", kind = "static")]
unsafe extern "C" {
    // #[link_name = "ext_random"]
    fn ext_random() -> i16;

}
pub fn random() -> i16 {
    unsafe { ext_random() }
}
