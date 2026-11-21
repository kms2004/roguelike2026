use std::{cell::RefCell, rc::Rc};

use crate::{
    prelude::*,
    ui::{interface::display_options, scrollable_list},
};

pub struct TabDebug {
    options: &'static [TabDebugOptions],
    selection: usize,
    is_inside: bool,
    data_ref: GameDataRef,
    deep_selection: usize,
}

#[derive(Clone, Copy)]
enum TabDebugOptions {
    WriteMessage,
    Teleport,
    ShowLoaded,
    PlaceObject,
    PlaceEntity,
    GiveItem,
    RemoveAt,
    HotLoad,
    DropData,
}

impl Into<&'static str> for TabDebugOptions {
    fn into(self) -> &'static str {
        match self {
            TabDebugOptions::WriteMessage => "write message",
            TabDebugOptions::Teleport => "teleport",
            TabDebugOptions::ShowLoaded => "show_loaded",
            TabDebugOptions::PlaceObject => "place object",
            TabDebugOptions::PlaceEntity => "place entity",
            TabDebugOptions::GiveItem => "give item",
            TabDebugOptions::HotLoad => "hot-load",
            TabDebugOptions::DropData => "drop-data",
            TabDebugOptions::RemoveAt => "remove at",
        }
    }
}

impl std::fmt::Display for TabDebugOptions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let value: &'static str = self.clone().into();
        write!(f, "{}", value)
    }
}

impl From<usize> for TabDebugOptions {
    fn from(value: usize) -> Self {
        match value {
            0 => TabDebugOptions::WriteMessage,
            1 => TabDebugOptions::Teleport,
            2 => TabDebugOptions::ShowLoaded,
            3 => TabDebugOptions::PlaceObject,
            4 => TabDebugOptions::PlaceEntity,
            5 => TabDebugOptions::GiveItem,
            6 => TabDebugOptions::HotLoad,
            7 => TabDebugOptions::DropData,
            8 => TabDebugOptions::RemoveAt,
            _ => panic!("Shouldn't be reachable, tune the code"),
        }
    }
}

impl From<&'static str> for TabDebugOptions {
    fn from(value: &'static str) -> Self {
        match value {
            "write message" => TabDebugOptions::WriteMessage,
            "teleport" => TabDebugOptions::Teleport,
            "show_loaded" => TabDebugOptions::ShowLoaded,
            "place object" => TabDebugOptions::PlaceObject,
            "place entity" => TabDebugOptions::PlaceEntity,
            "hot-load" => TabDebugOptions::HotLoad,
            "drop-data" => TabDebugOptions::DropData,
            "remove at" => TabDebugOptions::RemoveAt,
            "give item" => TabDebugOptions::GiveItem,
            _ => panic!("Unreachable least unfinished"),
        }
    }
}

impl TabDebug {
    pub fn new(data_ref: GameDataRef) -> TabDebug {
        TabDebug {
            options: &[
                TabDebugOptions::WriteMessage,
                TabDebugOptions::Teleport,
                TabDebugOptions::ShowLoaded,
                TabDebugOptions::PlaceObject,
                TabDebugOptions::PlaceEntity,
                TabDebugOptions::GiveItem,
                TabDebugOptions::HotLoad,
                TabDebugOptions::DropData,
                TabDebugOptions::RemoveAt,
            ],

            selection: 0,
            is_inside: false,
            data_ref,
            deep_selection: 0,
        }
    }
    pub fn selection_up(&mut self) {
        if self.is_inside {
            self.deep_selection = if self.deep_selection == 0 {
                0
            } else {
                self.deep_selection - 1
            };
        } else {
            self.selection = if self.selection == 0 {
                0
            } else {
                self.selection - 1
            };
        }
    }
    pub fn selection_down(&mut self) {
        if self.is_inside {
            self.deep_selection = match self.selection.into() {
                TabDebugOptions::PlaceObject => self.data_ref.borrow().environment.len() - 1,
                TabDebugOptions::PlaceEntity => self.data_ref.borrow().entities.len() - 1,
                TabDebugOptions::GiveItem => self.data_ref.borrow().items.len() - 1,
                _ => 0,
            }
            .min(self.deep_selection + 1);
        } else {
            self.selection = (self.options.len() - 1).min(self.selection + 1);
        }
    }
    pub fn run_option(
        &mut self,
        world_ref: &mut WorldRef,
        log: &mut Log,
        camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) {
        match self.selection.into() {
            TabDebugOptions::WriteMessage => {
                log.push_message(read_line());
            }
            TabDebugOptions::Teleport => {
                world_ref.set_callback(camera.pos() + HALF_CENTER, TeleportCallback {}.into_ref());
                flow.0 = FocusTarget::MapSelection
            }
            TabDebugOptions::ShowLoaded => self.is_inside = true,
            TabDebugOptions::PlaceObject => {
                if self.is_inside {
                    world_ref.set_callback(
                        camera.pos() + HALF_CENTER,
                        PlacementCallback {
                            preset: self.deep_selection,
                        }
                        .into_ref(),
                    );
                    flow.0 = FocusTarget::MapSelection
                } else {
                    self.is_inside = true;
                }
            }
            TabDebugOptions::PlaceEntity => {
                if self.is_inside {
                    world_ref.set_callback(
                        camera.pos() + HALF_CENTER,
                        EntityPlacementCallback {
                            preset: self.deep_selection,
                        }
                        .into_ref(),
                    );
                    flow.0 = FocusTarget::MapSelection
                } else {
                    self.is_inside = true;
                }
            }
            TabDebugOptions::HotLoad => match self
                .data_ref
                .borrow_mut()
                .load_file("./data/base/modules.txt")
            {
                Ok(_) => log.push_message("hot-load successfull".colour_fg(Colour::Green)),
                Err(err) => {
                    log.push_message(format!("hot-load failed: {:?}", err).colour_fg(Colour::Red))
                }
            },
            TabDebugOptions::DropData => flow.1 = InterruptCommand::DropData,
            TabDebugOptions::RemoveAt => {
                world_ref.set_callback(camera.pos() + HALF_CENTER, RemoveAtCallback {}.into_ref());
                flow.0 = FocusTarget::MapSelection
            }
            TabDebugOptions::GiveItem => {
                if self.is_inside {
                    let player = if let Some(player) = world_ref.get_player() {
                        player
                    } else {
                        return;
                    };
                    player.borrow_mut().inventory_push(&self.deep_selection);
                } else {
                    self.is_inside = true;
                }
            }
            #[allow(unused)]
            _ => (),
        }
    }
    fn write_datastats(&self, ui_buffer: &mut Buffer) {
        let data = self.data_ref.borrow();
        ui_buffer.push_text((0, 1), &format!("Classes: {}", data.classes.get_counter()));
        ui_buffer.push_text((0, 2), &format!("Skills: {}", data.skills.get_counter()));
        ui_buffer.push_text((0, 3), &format!("Races: {}", data.races.get_counter()));
        ui_buffer.push_text(
            (0, 4),
            &format!("EnvPreset: {}", data.environment.get_counter()),
        );
        ui_buffer.push_text(
            (0, 5),
            &format!("EntPreset: {}", data.entities.get_counter()),
        );
        ui_buffer.push_text((0, 6), &format!("Items: {}", data.items.get_counter()));
    }
    fn placement_list(&self, ui_buffer: &mut Buffer) {
        let data = self.data_ref.borrow();
        let names = data.environment.names();
        // that lovely list has to be ordered...
        scrollable_list::draw_scrollable_list(
            ui_buffer,
            &names,
            self.deep_selection,
            HEIGHT as usize,
            (0, 1),
        );
    }
    fn entity_placement_list(&self, ui_buffer: &mut Buffer) {
        let data = self.data_ref.borrow();
        let names = data.entities.names();
        // that lovely list has to be ordered...
        scrollable_list::draw_scrollable_list(
            ui_buffer,
            &names,
            self.deep_selection,
            HEIGHT as usize,
            (0, 1),
        );
    }
    fn give_item_list(&self, ui_buffer: &mut Buffer) {
        let data = self.data_ref.borrow();
        let names = data.items.names();
        // that lovely list has to be ordered...
        scrollable_list::draw_scrollable_list(
            ui_buffer,
            &names,
            self.deep_selection,
            HEIGHT as usize,
            (0, 1),
        );
    }
}

impl InterfaceTab for TabDebug {
    fn get_name(&self) -> &'static str {
        "DEBUG"
    }
    // returns whether
    fn key_press(
        &mut self,
        key: u8,
        world: &mut WorldRef,
        log: &mut Log,
        camera: &mut Camera,
        flow: &mut (FocusTarget, InterruptCommand),
    ) -> bool {
        match key {
            b'w' => self.selection_up(),
            b's' => self.selection_down(),
            b'q' => {
                if self.is_inside {
                    self.is_inside = false;
                    self.deep_selection = 0;
                } else {
                    return true;
                }
            }
            b'e' => {
                self.run_option(world, log, camera, flow);
            }
            _ => (),
        }
        false
    }
    fn write_buffer(&self, ui_buffer: &mut Buffer) {
        ui_buffer.push_text((0, 0), "DEBUG");
        if self.is_inside {
            match self.selection.into() {
                TabDebugOptions::ShowLoaded => self.write_datastats(ui_buffer),
                TabDebugOptions::PlaceObject => self.placement_list(ui_buffer),
                TabDebugOptions::PlaceEntity => self.entity_placement_list(ui_buffer),
                TabDebugOptions::GiveItem => self.give_item_list(ui_buffer),
                _ => ui_buffer.push_text_colour((0, 1), "no screen", Colour::Red.into()),
            }
        } else {
            display_options(
                self.options.iter().into(),
                self.selection,
                (0, 1),
                ui_buffer,
            );
        }
    }
}

#[derive(Debug)]
struct TeleportCallback {}

impl SelectorCallback for TeleportCallback {
    fn call(&self, world: &mut WorldRef, player: &PlayerRef) {
        if let Some(player) = player {
            *player.borrow_mut().get_pos_mut() = world.get_selector_pos()
        }
    }
}

#[derive(Debug)]
struct PlacementCallback {
    preset: usize,
}

impl SelectorCallback for PlacementCallback {
    fn call(&self, world: &mut WorldRef, _player: &PlayerRef) {
        _ = world.env_insert(self.preset, world.get_selector_pos(), true);
    }
}

#[derive(Debug)]
struct EntityPlacementCallback {
    preset: usize,
}

impl SelectorCallback for EntityPlacementCallback {
    fn call(&self, world: &mut WorldRef, _player: &PlayerRef) {
        _ = world.entity_insert(self.preset, world.get_selector_pos(), true);
    }
}

#[derive(Debug)]
struct RemoveAtCallback {}

impl SelectorCallback for RemoveAtCallback {
    fn call(&self, world: &mut WorldRef, _player: &PlayerRef) {
        world.free_space(world.get_selector_pos());
    }
}
