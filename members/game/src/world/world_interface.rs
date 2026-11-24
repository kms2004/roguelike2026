use crate::prelude::*;

pub trait WorldInterface: EntityInterface + EnvironmentInterface + ItemInterface {
    fn set_player(&mut self, player: &EntityRef);
    fn get_player(&self) -> Option<EntityRef>;
    fn get_player_inventory(&self) -> Option<InvRef> {
        match self.get_player() {
            Some(player) => player.get_inventory(),
            None => None,
        }
    }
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
        self.borrow().area_selector.pos
    }

    fn get_selector_callback(&self) -> Option<SelectorCallbackRef> {
        self.borrow().area_selector.callback()
    }

    fn set_callback(&mut self, pos: impl Into<Vec2>, callback: SelectorCallbackRef) {
        self.borrow_mut()
            .area_selector
            .reset(pos.into())
            .set_callback(callback);
    }

    fn free_space(&mut self, pos: impl Into<Vec2>) -> Result<(), ()> {
        match self.position_free(pos) {
            Ok(_) => Err(()),
            Err(err) => {
                match err {
                    MapOccupier::EnvObject(index) => {
                        self.borrow_mut().map.borrow_mut().environment.remove(index);
                    }
                    MapOccupier::Entitiy(index) => {
                        self.borrow_mut().map.borrow_mut().entities.remove(index);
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
            .map
            .borrow_mut()
            .entities
            .iter()
            .enumerate()
            .rfind(|(_, x)| x.get_pos() == pos)
        {
            return Err(MapOccupier::Entitiy(k));
        }
        if let Some((k, _)) = world
            .map
            .borrow_mut()
            .environment
            .iter()
            .enumerate()
            .rfind(|(_, x)| x.get_pos() == pos)
        {
            return Err(MapOccupier::EnvObject(k));
        }
        Ok(())
    }

    fn get_player(&self) -> Option<EntityRef> {
        self.borrow().player.clone()
    }
}
