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
    fn get_area_selector_pos(&self) -> Vec2;
    fn get_area_selector_callback(&self) -> Option<SelectorCallbackRef>;
    fn set_callback(&mut self, pos: impl Into<Vec2>, callback: SelectorCallbackRef);
    // returns Err on nothing being there
    fn free_space(&mut self, pos: impl Into<Vec2>) -> Result<(), ()>;
    fn position_free(&mut self, pos: impl Into<Vec2>) -> Result<(), MapOccupier>;
    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2);
    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2);
    fn get_invtab_inventory(&self) -> Option<InvRef>;
    fn set_invtab_inventory(&mut self, name: String, inv_ref: InvRef);
    fn reset_invtab(&mut self);
    fn get_invtab_name(&self) -> String;
    fn entities_around(&self, pos: impl Into<Vec2>, distance: i32) -> Vec<EntityRef>;
}

impl WorldInterface for WorldRef {
    fn set_player(&mut self, player: &EntityRef) {
        self.borrow_mut().player = Some(player.clone());
    }
    fn get_area_selector_pos(&self) -> Vec2 {
        self.borrow().area_selector.pos
    }

    fn get_area_selector_callback(&self) -> Option<SelectorCallbackRef> {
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
    fn move_by(&mut self, entity_ref: &EntityRef, v: Vec2) {
        let map_ref = self.borrow_mut().map.clone();
        let mut map = map_ref.borrow_mut();
        map.move_by(entity_ref, v, self.clone());
    }

    fn interact(&mut self, entity_ref: &EntityRef, dir: Vec2) {
        let map_ref = self.borrow_mut().map.clone();
        let mut map = map_ref.borrow_mut();
        map.interact(entity_ref, dir, self.clone());
    }

    fn get_invtab_inventory(&self) -> Option<InvRef> {
        if let InvTabSelector::Inventory(_, inv_ref) = &self.borrow().invtab_selector {
            return Some(inv_ref.clone());
        };

        self.get_player_inventory()
    }
    fn set_invtab_inventory(&mut self, name: String, inv_ref: InvRef) {
        self.borrow_mut().invtab_selector = InvTabSelector::Inventory(name, inv_ref)
    }

    fn reset_invtab(&mut self) {
        self.borrow_mut().invtab_selector = InvTabSelector::Player;
    }

    fn get_invtab_name(&self) -> String {
        match &self.borrow().invtab_selector {
            InvTabSelector::Player => "Player".to_string(),
            InvTabSelector::Inventory(name, _inv_ref) => name.to_string(),
        }
    }

    fn entities_around(&self, pos: impl Into<Vec2>, distance: i32) -> Vec<EntityRef> {
        let world = self.borrow();
        let pos = pos.into();
        world
            .map
            .borrow()
            .entities
            .iter()
            .filter(|entity| (pos - entity.borrow().get_pos()).len() <= distance)
            .map(|x| x.to_owned())
            .collect()
    }
}
