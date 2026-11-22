use crate::prelude::*;

#[test]
pub fn test_world_manipulate_entity() {
    let mut world = World::default().into_ref();
    let entity = Entity::default().pos((1, 1).into()).into_ref();
    assert!(world.entity_push(entity.clone()).is_ok());
    // cannot insert entity with one already at given position
    assert!(world.entity_push(entity.clone()).is_err());
    // remove should work
    assert!(world.entity_remat((1, 1)).is_ok());
    // remove should fail
    assert!(world.entity_remat((1, 1)).is_err());
    // insert should work
    assert!(world.entity_push(entity.clone()).is_ok());
    // test with environment
    let env = Wall::new((1, 2), '#', ColourDouble::default()).into_ref();
    let entity = Entity::default().pos((1, 2).into()).into_ref();
    assert!(world.env_push(env).is_ok());
    // insert shouldn't work
    assert!(world.entity_push(entity).is_err());
}

#[test]
pub fn test_world_manipulate_environment() {
    let mut world = World::default().into_ref();
    let env = Wall::new((1, 2), '#', ColourDouble::default()).into_ref();
    assert!(world.env_push(env.clone()).is_ok());
    // cannot insert environment object with one already at given position
    assert!(world.env_push(env.clone()).is_err());
    // remove should work
    assert!(world.env_remat((1, 1)).is_ok());
    // remove should fail
    assert!(world.env_remat((1, 1)).is_err());
    // insert should work
    assert!(world.env_push(env.clone()).is_ok());
    // test with entity
    // let env = Wall::new((1, 2), '#', ColourDouble::default()).into_ref();
    let entity = Entity::default().pos((1, 2).into()).into_ref();
    assert!(world.entity_push(entity).is_ok());
    // insert shouldn't work
    assert!(world.env_push(env).is_err());
}
