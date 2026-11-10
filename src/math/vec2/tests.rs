use crate::math::vec2::line_iter::Vec2Iter;

use super::Vec2;

#[test]
fn test_vec2_normal() {
    assert!((Vec2(1, 0).normal() == Vec2(1, 0)));
    assert!((Vec2(-1, 0).normal() == Vec2(-1, 0)));
    assert!((Vec2(0, 1).normal() == Vec2(0, 1)));
    assert!((Vec2(0, -1).normal() == Vec2(0, -1)));
}

#[test]
fn test_vec2_line_cardinal() {
    for signum in [1, -1] {
        let p1 = Vec2(0, 0);
        let p2 = Vec2(5, 0) * signum;
        assert!((p2 - p1).is_cardinal());
        let mut path = Vec2::line(p1, p2);
        while let Some(tile) = path.next() {
            println!("{}\n", tile);
            assert!(
                [Vec2(1, 0), Vec2(2, 0), Vec2(3, 0), Vec2(4, 0), Vec2(5, 0)]
                    .contains(&(tile * signum))
            )
        }
        let p1 = Vec2(0, 0);
        let p2 = Vec2(0, 5) * signum;
        assert!((p2 - p1).is_cardinal());
        let mut path = Vec2::line(p1, p2);
        while let Some(tile) = path.next() {
            assert!(
                [Vec2(0, 1), Vec2(0, 2), Vec2(0, 3), Vec2(0, 4), Vec2(0, 5)]
                    .contains(&(tile * signum))
            )
        }
    }
}

#[test]
fn test_vec2_line_angled() {
    let p1 = Vec2(0, 0);
    let p2 = Vec2(5, 2);
    let mut iter = Vec2::line(p1, p2);
    for _ in 0..(p2 - p1).len() {
        if let Some(tile) = iter.next() {
            println!("{}", tile);
        }
    }
}
