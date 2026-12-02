use crate::prelude::*;
use std::{
    io::{Read, Write},
    sync::MutexGuard,
    thread::sleep,
    time::Duration,
};

pub struct Window {
    pub world_ref: WorldRef,
    pub world_buffer: Buffer,
    pub ui_buffer: Buffer,
    pub interface: InterfaceScreen,
    pub focus_target: FocusTarget,
    reader: std::io::Stdin,
    pub camera: Camera,
    pub player_controls: PlayerControls,
    pub do_run: bool,
    // pub interrupt: GameCommand,
}

impl Window {
    pub fn new() -> Window {
        let game_data = GameData::default().into_ref();
        let world_ref = World {
            data: game_data.clone(),
            ..Default::default()
        }
        .into_ref();
        Window {
            world_ref: world_ref.clone(),
            world_buffer: Buffer::game_buffer(),
            ui_buffer: Buffer::ui_buffer(),
            interface: InterfaceScreen::new(world_ref),
            focus_target: FocusTarget::Player,
            reader: std::io::stdin(),
            camera: Camera::new(Vec2(WIDTH, HEIGHT)),
            player_controls: PlayerControls::new(),
            do_run: false, // interrupt: GameCommand::None,
        }
    }
    pub fn set_player(&mut self, ent_ref: &EntityRef) {
        self.player_controls.set_player(ent_ref);
        self.world_ref.set_player(ent_ref);
    }
    pub fn nominate_player(&mut self, index: usize) {
        // let world = self.world_ref.borrow();
        let player = if let Some(entity) = self.world_ref.get_entity(index) {
            entity.clone()
        } else {
            return;
        };
        // explicitly drop to release self
        self.set_player(&player);
        self.camera.center(player.get_pos());
    }
    pub fn add_entity(&mut self, entity: EntityRef) -> Result<(), PlacingError> {
        self.world_ref.entity_push(entity)?;
        self.world_buffer.update();
        Ok(())
    }
    pub fn add_sprite(
        &mut self,
        env_key: EnvKey,
        pos: impl Into<Vec2>,
    ) -> Result<(), PlacingError> {
        self.world_ref.env_insert(env_key, pos, false)?;
        self.world_buffer.update();
        Ok(())
    }
    pub fn run(&mut self) {
        unsafe { disable_canonical_mode() };
        self.do_run = true;
        while self.do_run {
            self.draw();
            self.process();
        }
        #[cfg(feature = "alternative_screen")]
        print!("\x1B[?1049l");
        unsafe { enable_canonical_mode() }
    }
    pub fn center_camera(&mut self, center: Vec2) {
        self.camera.center(center);
        self.world_buffer.update();
    }

    fn push_into_buffer(
        visuals: &[impl Visual],
        buffer: &mut MutexGuard<'_, [(char, ColourDouble)]>,
        processed: &mut u8,
        updates: &mut u8,
        camera: &mut Camera,
        highlights: &[Vec2],
    ) {
        visuals.iter().for_each(|object| {
            *processed += 1;
            if let Some(index) = object.get_index(camera.pos(), camera.viewport())
                && let Some(spot) = buffer.get_mut(index as usize)
            {
                *updates += 1;
                *spot = (object.get_char(), object.get_colour());
            }
        });
        highlights.iter().for_each(|pos| {
            if let Some(index) = pos.get_index(camera.pos(), camera.viewport())
                && let Some(spot) = buffer.get_mut(index as usize)
            {
                spot.1 = spot.1.with_bg(Colour::Green)
            }
        });
    }
    pub fn draw(&mut self) {
        let mut updates = 0;
        let mut processed = 0;
        let world = self.world_ref.borrow();
        // clear the buffers
        self.world_buffer.clear();
        self.ui_buffer.clear();
        let mut highlights = Vec::new();
        if self.focus_target == FocusTarget::MapSelection {
            highlights.push(world.area_selector.pos)
        }
        if let Ok(mut buffer) = self.world_buffer.lock() {
            Window::push_into_buffer(
                &world.map.borrow().environment,
                &mut buffer,
                &mut processed,
                &mut updates,
                &mut self.camera,
                &highlights,
            );
            Window::push_into_buffer(
                &world.map.borrow().entities,
                &mut buffer,
                &mut processed,
                &mut updates,
                &mut self.camera,
                &highlights,
            );
            // print!("{esc}c", esc = 27 as char);
            print!("\x1b[2J\x1b[0;0H");
            self.interface.write_buffer(&mut self.ui_buffer);
            if SLOW {
                sleep(Duration::from_secs(1));
            }
            if let Ok(ui_buffer) = self.ui_buffer.lock() {
                for y in 0..HEIGHT {
                    print!("|");
                    for x in 0..WIDTH {
                        if let Some(spot) = buffer.get((x + y * WIDTH) as usize) {
                            print!("{}", spot.0.colour(spot.1));
                        }
                    }
                    print!("|");
                    if self.focus_target == FocusTarget::Interface {
                        for x in 0..WIDTH / 2 {
                            if let Some(spot) = ui_buffer.get((x + y * WIDTH / 2) as usize) {
                                print!("{}", spot.0.colour(spot.1));
                            }
                        }
                    } else {
                        for x in 0..WIDTH / 2 {
                            if let Some(spot) = ui_buffer.get((x + y * WIDTH / 2) as usize) {
                                print!("{}", spot.0.colour(MONO_TEXT));
                            }
                        }
                    }
                    println!();
                }
            }
            if let Some(messages) = GAME_LOG.get_messages() {
                messages.for_each(|(n, msg)| println!("{n}.{msg}"));
            }
        }
    }
    pub fn process(&mut self) {
        let mut buffer = [0, 0];
        // let mut input = self.reader.lock();
        while self.reader.read(&mut buffer).is_ok() {
            if buffer[0] != 10 {
                break;
            }
        }
        // SOME CODES START WITH THE SAME AS ESC, HANDLE THAT
        if buffer[0] == 27 && buffer[1] != 0 {
            buffer[0] = buffer[1];
        }
        // if buffer[1] != 0 {
        //     self.log
        //         .push_message(format!("secondary {}", buffer[1] as i32));
        // }
        match buffer[0] {
            // b'q' => self.do_run = false,
            PAGE_UP => GAME_LOG.inc_offset(),
            PAGE_DOWN => GAME_LOG.dec_offset(),
            // 9 => (),  // TAB
            // 27 => (), // ESC
            91 | 126 => (),
            _ => {
                self.focus_target = FocusTarget::key_press::<Self, InterfaceScreen>(
                    self.focus_target,
                    buffer[0],
                    self,
                )
            } // _ => self.log.push_message(buffer[0]),
        }
        // handle possible commands
        while let Some(command) = COMMAND_QUEUE.read() {
            match command {
                GameCommand::DropData => self.drop_data(),
                GameCommand::QuitGame => self.do_run = false,
                GameCommand::ChangeFocus(focus_target) => self.focus_target = focus_target,
                GameCommand::InterfaceMenu(menu_str) => self.interface.select_by_name(menu_str),
            }
        }
        self.interface.update();
        // println!(">> {}", buffer[0]);
    }
    pub fn drop_data(&mut self) {
        // decide on the filename
        let mut writer;
        let mut filename;
        loop {
            filename = format!(
                "data_drop-{:05}-{:05}.txt",
                random() % 10000,
                random() % 10000
            );
            if let Ok(file) = std::fs::File::create_new(&filename) {
                writer = file;
                break;
            }
        }
        match writer.write_all(&format!("{:#?}", self.world_ref).into_bytes()) {
            Ok(_) => GAME_LOG
                .push_message(format!("dropped data to {filename}").colour_fg(Colour::Green)),

            Err(err) => GAME_LOG.push_messages([
                format!("error {:?}", err).colour_fg(Colour::Red),
                format!("failed to drop data to {filename}").colour_fg(Colour::Red),
            ]),
        };
    }
}

impl WindowInterface<InterfaceScreen> for Window {
    fn get_mut_player_controls(&mut self) -> &mut PlayerControls {
        &mut self.player_controls
    }

    fn get_player_controls(&self) -> &PlayerControls {
        &self.player_controls
    }

    fn get_world_ref(&self) -> WorldRef {
        self.world_ref.clone()
    }

    fn update_world_buffer(&mut self) {
        self.world_buffer.update();
    }

    fn get_mut_camera(&mut self) -> &mut Camera {
        &mut self.camera
    }

    fn get_camera(&self) -> &Camera {
        &self.camera
    }

    fn get_interface(&self) -> InterfaceScreen {
        self.interface.clone()
    }
}
