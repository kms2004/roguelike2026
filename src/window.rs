pub use crate::prelude::*;
use crate::{
    colors::{ApplyColour, ColourDouble},
    extern_c::{disable_canonical_mode, enable_canonical_mode},
};
use std::{
    io::Read,
    sync::{Arc, Mutex},
    thread::sleep,
    time::Duration,
};
pub struct Window {
    // size: Vec2,
    pub world: World,
    // pub objects: Vec<Rc<Box<dyn Visual>>>,
    world_buffer: Buffer,
    ui_buffer: Buffer,
    reader: std::io::Stdin,
    camera: Vec2,
    player: Option<EntityRef>,
    do_run: bool,
}

impl Window {
    pub fn new() -> Window {
        Window {
            world: World::default(),
            world_buffer: Buffer::game_buffer(),
            ui_buffer: Buffer::ui_buffer(),
            reader: std::io::stdin(),
            camera: (0, 0),
            player: None,
            do_run: false,
        }
    }
    pub fn center_camera(&mut self, center: Vec2) {
        self.camera = (
            center.0 - WIDTH.strict_div(2),
            center.1 - HEIGHT.strict_div(2),
        );
    }
    pub fn nominate_player(&mut self, index: usize) {
        if let Some(entity) = self.world.entities.get(index) {
            self.player = Some(entity.clone());
            self.center_camera(entity.get_pos());
        }
    }
    pub fn add_entity(&mut self, entity: EntityRef) {
        self.world.entities.push(entity);
        self.world_buffer.update();
    }
    pub fn add_sprite(&mut self, object: EnvRef) {
        self.world.environment.push(object);
        self.world_buffer.update();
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
    pub fn draw(&mut self) {
        let mut updates = 0;
        let mut processed = 0;
        // clear the buffers
        self.world_buffer.clear();
        self.ui_buffer.clear();
        if let Ok(mut buffer) = self.world_buffer.lock() {
            World::push_into_buffer(
                &self.world.environment,
                &mut buffer,
                &mut processed,
                &mut updates,
                &mut self.camera,
            );
            World::push_into_buffer(
                &self.world.entities,
                &mut buffer,
                &mut processed,
                &mut updates,
                &mut self.camera,
            );
            print!("{esc}c", esc = 27 as char);
            self.ui_buffer.push_text(
                (0, 0),
                &format!(
                    "processed: {} -> updated: {} | camera: {:?}",
                    processed, updates, self.camera
                ),
            );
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
                    for x in 0..WIDTH / 2 {
                        if let Some(spot) = ui_buffer.get((x + y * WIDTH / 2) as usize) {
                            print!("{}", spot.0.colour(spot.1));
                        }
                    }
                    println!();
                }
            }
        }
    }
    pub fn process(&mut self) {
        let mut buffer = [0];
        let mut input = self.reader.lock();
        while input.read_exact(&mut buffer).is_ok() {
            if buffer[0] != 10 {
                break;
            }
        }
        if buffer[0] == b'q' {
            self.do_run = false;
        }
        if let Some(player) = &self.player {
            player_process(player, &mut self.world, buffer[0]);
            self.center_camera(player.get_pos());
            self.world_buffer.update();
        }
        // println!(">> {}", buffer[0]);
    }
    // pub fn camera_move(&mut self, input: u8) {
    //     match input {
    //         66 => self.camera.1 += 1,
    //         65 => self.camera.1 -= 1,
    //         67 => self.camera.0 += 1,
    //         68 => self.camera.0 -= 1,
    //         _ => return,
    //     }
    // }
}
