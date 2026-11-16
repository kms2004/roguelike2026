use crate::{
    colors::MONO_TEXT, player_controls::PlayerControls, prelude::*, ui::focus_target::FocusTarget,
};
use std::{io::Read, thread::sleep, time::Duration};

pub struct Window {
    pub world: World,
    pub world_buffer: Buffer,
    pub ui_buffer: Buffer,
    pub log: Log,
    pub interface: InterfaceScreen,
    pub focus_target: FocusTarget,
    reader: std::io::Stdin,
    pub camera: Camera,
    pub player_controls: PlayerControls,
    pub do_run: bool,
    pub interrupt: InterruptCommand,
}

impl Window {
    pub fn new() -> Window {
        let game_data = GameData::default().into_ref();
        Window {
            world: World {
                data: game_data.clone(),
                ..Default::default()
            },
            world_buffer: Buffer::game_buffer(),
            ui_buffer: Buffer::ui_buffer(),
            log: Log::new(),
            interface: InterfaceScreen::new(game_data),
            focus_target: FocusTarget::Player,
            reader: std::io::stdin(),
            camera: Camera::new(),
            player_controls: PlayerControls::new(),
            do_run: false,
            interrupt: InterruptCommand::None,
        }
    }
    pub fn nominate_player(&mut self, index: usize) {
        if let Some(entity) = self.world.entities.get(index) {
            self.player_controls.set_player(entity.clone());
            self.camera.center(entity.get_pos());
        }
    }
    pub fn add_entity(&mut self, entity: EntityRef) -> Result<(), InsertionError> {
        self.world.entity_push(entity)?;
        self.world_buffer.update();
        Ok(())
    }
    pub fn add_sprite(&mut self, object: EnvRef) -> Result<(), InsertionError> {
        self.world.env_push(object)?;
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
        unsafe { enable_canonical_mode() }
    }
    pub fn center_camera(&mut self, center: Vec2) {
        self.camera.center(center);
        self.world_buffer.update();
    }
    pub fn draw(&mut self) {
        let mut updates = 0;
        let mut processed = 0;
        // clear the buffers
        self.world_buffer.clear();
        self.ui_buffer.clear();
        let mut highlights = Vec::new();
        if self.focus_target == FocusTarget::MapSelection {
            highlights.push(self.world.selector.pos)
        }
        if let Ok(mut buffer) = self.world_buffer.lock() {
            World::push_into_buffer(
                &self.world.environment,
                &mut buffer,
                &mut processed,
                &mut updates,
                &mut self.camera,
                &highlights,
            );
            World::push_into_buffer(
                &self.world.entities,
                &mut buffer,
                &mut processed,
                &mut updates,
                &mut self.camera,
                &highlights,
            );
            print!("{esc}c", esc = 27 as char);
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
            self.log
                .get_messages()
                .for_each(|(n, msg)| println!("{n}.{msg}"));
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
            PAGE_UP => self.log.inc_offset(self.log.length()),
            PAGE_DOWN => self.log.dec_offset(self.log.length()),
            // 9 => (),  // TAB
            // 27 => (), // ESC
            91 | 126 => (),
            _ => (self.focus_target, self.interrupt) = self.focus_target.key_press(buffer[0], self), // _ => self.log.push_message(buffer[0]),
        }
        // handle possible interrupt
        match self.interrupt {
            InterruptCommand::QuitGame => self.do_run = false,
            InterruptCommand::None => (),
        }
        // println!(">> {}", buffer[0]);
    }
}
