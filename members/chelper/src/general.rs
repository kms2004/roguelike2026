#[link(name = "general", kind = "static")]
unsafe extern "C" {
    // #[link_name = "ext_random"]
    fn ext_random_init();
    fn ext_random() -> i16;
    fn ext_random_chance(chance: f32) -> i16;
}

pub fn random_init() {
    unsafe {
        ext_random_init();
    }
}

pub fn random() -> i16 {
    unsafe { ext_random() }
}

pub fn random_usize() -> usize {
    unsafe { ext_random() as usize }
}

pub fn random_chance(chance: f32) -> bool {
    unsafe { ext_random_chance(chance) == 0 }
}
