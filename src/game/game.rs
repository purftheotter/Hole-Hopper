use rapier2d::prelude::*;

use std::time::Instant;

use sdl2::EventPump;
use sdl2::ttf::*;

use crate::render_context::RenderContext;
use crate::rendering::*;
use crate::rendering::debug::*;
use crate::physics_world::PhysicsWorld;
use crate::game::input::*;
use crate::entity::*;
use crate::systems::player_movement::apply_player_movement;


pub struct Game {
    pub render_context: RenderContext,
    pub event_pump: EventPump,
    pub running: bool,
    pub debug_mode: bool,
    pub physics_world: PhysicsWorld,
    pub entities: Vec<Entity>,
    pub slots: Vec<Slot>,
    pub free_slots: Vec<u32>,
    pub player_id: Option<EntityId>,
    pub fps_text: String,
}

impl Game {
    pub fn new() -> Result<Self, String> {
        let physics_world = PhysicsWorld::new(Vec2::new(0.0, 9.81));

        //Initialize sdl2
        let sdl_context = sdl2::init()?;
        let video_subsystem = sdl_context.video()?;

        let screen_width = 1920;
        let screen_height = 1080;


        //Create window
        let window = video_subsystem
            .window("WOG", screen_width, screen_height)
            .fullscreen_desktop()
            .build()
            .unwrap();

        //Create canvas
        let mut canvas = window
            .into_canvas()
            .present_vsync()
            .accelerated()
            .build()
            .unwrap();

        canvas.set_blend_mode(sdl2::render::BlendMode::BLEND);

        let assets = Assets::new();

        //create ttf_context
        let ttf_context: &'static Sdl2TtfContext =
            Box::leak(Box::new(init().map_err(|e| e.to_string())?));
        let render_context= RenderContext::new(
                canvas,
                assets,
                ttf_context,
                12.0,
                0.1,
            );

        //Event pump
        let event_pump = sdl_context.event_pump()?;

        //entities
        let entities = vec![];

        let slots = vec![];

        let free_slots = vec![];

        let fps_text = String::new();

        Ok(Self {
            render_context,
            physics_world,
            event_pump,
            entities,
            running: true,
            debug_mode:false,
            player_id: None,
            slots,
            free_slots,
            fps_text,
        })
    }

    pub fn load_textures(
        &mut self,
    ) -> Result<(), String> {
        //texture creator
        let texture_creator =
            self.render_context.canvas.texture_creator();

        self.render_context.assets.load_texture(
            &texture_creator,
            "background",
            "assets/textures/background.png"
        )?;

        self.render_context.assets.load_texture(
            &texture_creator,
            "player",
            "assets/textures/player.png"
        )?;

        Ok(())
    }

    pub fn load_fonts(
        &mut self,
    ) -> Result<(), String> {
        self.render_context.assets.load_font(
            &self.render_context.ttf_context,
            "ui_16",
            "assets/fonts/CodeNewRomanNerdFontMono-Regular.otf",
            16,
            )?;

        Ok(())

    }

    pub fn load_world(
        &mut self,
    ) -> Result<(), String> {
        let player = spawn_player(
            Pose2::new(Vec2::ZERO, 0.0),
            &mut self.physics_world.rigid_body_set,
            &mut self.physics_world.collider_set,
            &self.render_context.assets
        );

        self.add_entity(player, true);

        let test_platform = create_platform(
            SharedShape::convex_polyline(vec![
                Vec2::new(2.0, 1.0),
                Vec2::new(-2.0, 1.0),
                Vec2::new(-2.0, -1.0),
                Vec2::new(2.0, -1.0),
            ]).unwrap(),
            true,
            false,
            vec![Vec2::new(0.0, 5.0)],
            None,
            2.0,
            &mut self.physics_world.rigid_body_set,
            &mut self.physics_world.collider_set,
            &self.render_context.assets,
        );

        self.add_entity(test_platform, false);

        Ok(())
    }

    pub fn run(&mut self) -> Result<(), String> {
        self.load_textures()?;

        self.load_fonts()?;

        self.load_world()?;

        println!("renderer: {}", self.render_context.canvas.info().name);

        self.update_screen_size();

        //setup for making the loop run at a consistent rate and fps monitor
        let mut last_frame = Instant::now();
        let refresh = self.render_context.canvas.window()
            .display_mode().map(|m| m.refresh_rate).unwrap_or(60);
        let (mut frames, mut worst, mut timer) = (0u32, 0.0f32, 0.0f32);

        while self.running {
            
            let current_frame = Instant::now();

            let dt = current_frame.duration_since(last_frame).as_secs_f32();

            last_frame = current_frame;

            self.update_screen_size();

            self.handle_input();
            self.update_player();
            
            self.physics_world.step(dt);

            self.sync_position();

            self.update_camera_pos();

            self.render().expect("Render Failed");

            self.debug_render()?;

            (frames, worst, timer) = self.update_fps(refresh, frames, worst, timer, dt)?;

            self.render_context.present();

        }

        Ok(())
    }

    pub fn sync_position(&mut self) {
        for entity in self.entities.iter_mut() {
            let rigid_body = 
                self.physics_world.rigid_body_set
                .get(entity.rigid_body_handle)
                .unwrap();
            entity.position = *rigid_body.position();
        }
    }

    pub fn update_screen_size(&mut self) {
        self.render_context.update_screen_size();
    }

    pub fn update_fps(
        &mut self,
        refresh: i32,
        mut frames: u32,
        mut worst: f32,
        mut timer: f32,
        dt: f32,
    ) -> Result<(u32, f32, f32), String> {
        frames += 1;
        worst = worst.max(dt);
        timer += dt;

        if timer >= 1.0 {
            self.fps_text = format!(
                "{frames} fps (display {refresh} Hz), worst frame {:.1} ms",
                worst * 1000.0
            );
            frames = 0;
            worst = 0.0;
            timer = 0.0;
        }

        Ok((frames, worst, timer))
    }

    pub fn handle_input(&mut self) {
        if let Some(index) = self.player_id.and_then(|id| self.index_of(id)) {
            let keyboard_state = self.event_pump.keyboard_state();
            player_input(&keyboard_state, &mut self.entities[index]);
        }

        exiting_and_debug_input(
            &mut self.event_pump,
            &mut self.debug_mode,
            &mut self.running
        );
    }

    pub fn update_player(&mut self) {
        let player_id = self.player_id.unwrap().clone();
        let player_index = self.index_of(player_id).unwrap();
        let player = &mut self.entities[player_index];
        apply_player_movement(player, &mut self.physics_world);
    }

    pub fn update_camera_pos(&mut self) {
        let Some(pos) = self.player_id
            .and_then(|id| self.get_entity(id))
            .map(|e| e.position)
        else {
            return;
        };

        self.render_context.camera_position = pos;
        self.render_context.camera_position.rotation = Rot2::new(0.0);
    }

    pub fn render(
        &mut self,
    ) -> Result<(), String> {
        self.render_context.render_bg("background", 1.0, 5.0)?;

        for entity in self.entities.iter_mut() {
            entity.render(&mut self.render_context);
        }

        Ok(())
    }

    pub fn debug_render(&mut self) -> Result<(), String> {
        if !self.debug_mode {
            return Ok(())
        }

        println!("debug render");

        render_text_cached(
            &mut self.render_context,
            "fps",
            "ui_16",
            &self.fps_text,
            sdl2::pixels::Color::RGB(50, 255, 50),
            10.0,
            10.0,
        )?;

        for entity in self.entities.iter(){
            render_hitbox(
                entity,
                &self.physics_world,
                &mut self.render_context
            )?
        }

        Ok(())  
    }

    pub fn add_entity(
        &mut self,
        mut entity: Entity,
        is_player: bool
    ) -> EntityId {
        let index = self.entities.len();

        let id = if let Some(slot) = self.free_slots.pop() {
            let s = &mut self.slots[slot as usize];
            s.index = Some(index);
            EntityId { slot, generation: s.generation}
        } else {
            let slot = self.slots.len() as u32;
            self.slots.push(Slot { generation: 0, index: Some(index)});
            EntityId { slot, generation: 0 }
        };

        entity.id = id;
        self.entities.push(entity);

        if is_player {
            self.player_id = Some(id);
        }
        id
    }

    fn index_of(&self, id: EntityId) -> Option<usize> {
        let slot = self.slots.get(id.slot as usize)?;
        if slot.generation != id.generation {
            return None;
        }
        slot.index
    }

    pub fn get_entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(self.index_of(id)?)
    }

    #[allow(unused)]
    pub fn get_mut_entity(
        &mut self,
        id: EntityId
        ) -> Option<&mut Entity> {
        let index = self.index_of(id)?;
        self.entities.get_mut(index)
    }

    #[allow(unused)]
    pub fn remove_entity(&mut self, id: EntityId) -> Option<Entity> {
        let index = self.index_of(id)?;
        let removed = self.entities.swap_remove(index);

        if index < self.entities.len() {
            let moved = self.entities[index].id;
            self.slots[moved.slot as usize].index = Some(index);
        }

        let slot = &mut self.slots[id.slot as usize];
        slot.index = None;
        slot.generation = slot.generation.wrapping_add(1);
        self.free_slots.push(id.slot);

        self.physics_world.rigid_body_set.remove(
            removed.rigid_body_handle,
            &mut self.physics_world.island_manager,
            &mut self.physics_world.collider_set,
            &mut self.physics_world.impulse_joint_set,
            &mut self.physics_world.multibody_joint_set,
            true,
        );

        if self.player_id == Some(id) {
            self.player_id = None;
        }
        Some(removed)
    }
}
