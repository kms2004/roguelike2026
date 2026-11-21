use crate::random_chance;

#[test]
pub fn test_random_chance() {
    let mut failed = false;
    let max = 1_000_000;
    let error_margin = 0.001;
    let erm = (max as f32 * error_margin) as usize;
    println!("error margin: {} ({}%)", erm, error_margin);
    for chance in [0.1, 0.125, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875, 0.9] {
        // let loot = LootEntry::new(chance, 0, 1);
        let count: usize = (0..max)
            .map(|_| if random_chance(chance) == 0 { 1 } else { 0 })
            .sum();
        if count.abs_diff((max as f32 * chance) as usize) > erm {
            failed = true;
            print!("\u{1b}[31m");
            print!("(+-{})", count.abs_diff((max as f32 * chance) as usize));
        } else {
            print!("\u{1b}[32m")
        }
        println!(
            "\t{:.03}: {}/{} ({}%)",
            chance,
            count,
            max,
            (count as f32) / (max as f32)
        );
    }
    print!("\u{1b}[37m");
    if failed {
        panic!("random function not within error margin");
    }
}
