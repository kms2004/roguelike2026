use crate::prelude::*;

pub fn rect_room(
    corner: impl Into<Vec2>,
    size: impl Into<Vec2>,
    env_key: EnvKey,
    world: &mut impl EnvironmentInterface,
) {
    let size = size.into();
    let corner = corner.into();
    // vec.reserve((size.sum() * 2 - 4) as usize);
    for y in 0..size.1 + 1 {
        let _ = world.env_insert(env_key, (corner.0, corner.1 + y), true);
        let _ = world.env_insert(env_key, (corner.0 + size.0, corner.1 + y), true);
    }
    for x in 1..size.0 {
        let _ = world.env_insert(env_key, (corner.0 + x, corner.1), true);
        let _ = world.env_insert(env_key, (corner.0 + x, corner.1 + size.1), true);
    }
}
