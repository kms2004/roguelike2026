use crate::loader::InventoryGenerator;

#[test]
pub fn test_autosuccess_check_loot() {
    chelper::random_init();
    let mut table = InventoryGenerator::default();
    table.push_entry(0.5, 0, 1);
    println!("{:#?}", table.generate());
}
