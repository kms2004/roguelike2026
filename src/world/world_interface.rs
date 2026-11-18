use crate::prelude::*;

pub trait WorldInterface: EntityInterface + EnvironmentInterface + ItemInterface {
    fn set_player(&mut self, player: &EntityRef);
    fn get_player(&self) -> Option<EntityRef>;
    fn get_selector_pos(&self) -> Vec2;
    fn get_selector_callback(&self) -> Option<SelectorCallbackRef>;
    fn set_callback(&mut self, pos: impl Into<Vec2>, callback: SelectorCallbackRef);
    // returns Err on nothing being there
    fn free_space(&mut self, pos: impl Into<Vec2>) -> Result<(), ()>;
    fn position_free(&mut self, pos: impl Into<Vec2>) -> Result<(), MapOccupier>;
}

impl WorldInterface for WorldRef {
    fn set_player(&mut self, player: &EntityRef) {
        self.borrow_mut().player = Some(player.clone());
    }
    fn get_selector_pos(&self) -> Vec2 {
        self.borrow().selector.pos
    }

    fn get_selector_callback(&self) -> Option<SelectorCallbackRef> {
        self.borrow().selector.callback()
    }

    fn set_callback(&mut self, pos: impl Into<Vec2>, callback: SelectorCallbackRef) {
        self.borrow_mut()
            .selector
            .reset(pos.into())
            .set_callback(callback);
    }

    fn free_space(&mut self, pos: impl Into<Vec2>) -> Result<(), ()> {
        match self.position_free(pos) {
            Ok(_) => Err(()),
            Err(err) => {
                match err {
                    MapOccupier::EnvObject(index) => {
                        self.borrow_mut().environment.remove(index);
                    }
                    MapOccupier::Entitiy(index) => {
                        self.borrow_mut().entities.remove(index);
                    }
                }
                Ok(())
            }
        }
    }
    fn position_free(&mut self, pos: impl Into<Vec2>) -> Result<(), MapOccupier> {
        let pos = pos.into();
        let world = self.borrow_mut();
        if let Some((k, _)) = world
            .entities
            .iter()
            .enumerate()
            .filter(|(_, x)| x.get_pos() == pos)
            .last()
        {
            return Err(MapOccupier::Entitiy(k));
        }
        if let Some((k, _)) = world
            .environment
            .iter()
            .enumerate()
            .filter(|(_, x)| x.get_pos() == pos)
            .last()
        {
            return Err(MapOccupier::EnvObject(k));
        }
        return Ok(());
    }

    fn get_player(&self) -> Option<EntityRef> {
        self.borrow().player.clone()
    }
}
