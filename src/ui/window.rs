use crate::prelude::*;
use std::{io::Read, thread::sleep, time::Duration};

pub struct Window {
    // size: Vec2,
    pub world: World,
    // pub objects: Vec<Rc<Box<dyn Visual>>>,
    world_buffer: Buffer,
    ui_buffer: Buffer,
    log: Log,
    reader: std::io::Stdin,
    camera: Camera,
    player: Option<EntityRef>,
    do_run: bool,
}

impl Window {
    pub fn new() -> Window {
        Window {
            world: World::default(),
            world_buffer: Buffer::game_buffer(),
            ui_buffer: Buffer::ui_buffer(),
            log: Log::new(),
            reader: std::io::stdin(),
            camera: Camera::new(),
            player: None,
            do_run: false,
        }
    }
    pub fn nominate_player(&mut self, index: usize) {
        if let Some(entity) = self.world.entities.get(index) {
            self.player = Some(entity.clone());
            self.camera.center(entity.get_pos());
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
                (0, 0).into(),
                &format!(
                    "processed: {} -> updated: {} | camera: {}",
                    processed,
                    updates,
                    self.camera.pos()
                ),
            );
            self.ui_buffer
                .push_text((0, 2).into(), &format!("rand:{}", random()));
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
            self.log
                .get_messages()
                .for_each(|(n, msg)| println!("{n}.{msg}"));
        }
    }
    pub fn process(&mut self) {
        // TODO: Buffer definitely can take more data
        let mut buffer = [0];
        let mut input = self.reader.lock();
        while input.read_exact(&mut buffer).is_ok() {
            if buffer[0] != 10 {
                break;
            }
        }
        match buffer[0] {
            b'q' => self.do_run = false,
            PAGE_UP => self.log.inc_offset(self.log.length()),
            PAGE_DOWN => self.log.dec_offset(self.log.length()),
            b'w' | b'd' | b'a' | b's' => {
                if let Some(player) = &self.player {
                    player_process(player, &mut self.world, buffer[0]);
                    self.camera.center(player.get_pos());
                    self.world_buffer.update();
                }
            }
            27 | 91 | 126 => (),
            _ => (), //self.log.push_message(buffer[0]),
        }

        // println!(">> {}", buffer[0]);
    }
}
