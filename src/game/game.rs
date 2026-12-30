use rapier2d::prelude::*;

use std::time::Instant;

use sdl2::EventPump;
use sdl2::ttf::*;

use crate::components::platform::RawPlatformComponent;
use crate::render_context::RenderContext;
use crate::rendering::*;
use crate::rendering::debug::*;
use crate::physics_world::PhysicsWorld;
use crate::game::input::*; 
use crate::assets::level::*;
use crate::entity::*;
use crate::systems::player_movement::apply_player_inputs;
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
        let physics_world = PhysicsWorld::new(Vec2::new(0.0, 50.0));

        //Initialize sdl2
        let sdl_context = sdl2::init()?;
        let video_subsystem = sdl_context.video()?;

        let screen_width = 1920;
        let screen_height = 1080;


        //Create window
        let window = video_subsystem
            .window("WOG", screen_width, screen_height)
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
            "player_normal",
            "assets/textures/player_normal.png"
        )?;

        self.render_context.assets.load_texture(
            &texture_creator,
            "player_blackhole",
            "assets/textures/player_blackhole.png",
        )?;

        self.render_context.assets.load_texture(
            &texture_creator,
            "player_whitehole",
            "assets/textures/player_whitehole.png",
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

    pub fn load_level(
        &mut self,
        level: Level,
    ) -> Result<(), String> {
        if !self.entities.is_empty() {
            let entity_ids: Vec<_> = self.entities.iter().map(|e| e.id).collect();
            for entity_id in entity_ids {
                self.remove_entity(entity_id);
            }
        }

        let player = spawn_player(
            Pose2::new(level.player_spawn_point, 0.0),
            &mut self.physics_world.collider_set,
        );

        self.add_entity(player, true);

        for raw_platform in level.platforms {
            let platform_component = 
                raw_platform.build(&mut self.physics_world.collider_set);
            let platform = create_platform_with_component(platform_component);
            self.add_entity(platform, false);
        }

        Ok(())
    }

    fn create_level(&mut self) -> Result<(), String> {
        let level = Level {
            player_spawn_point: Vec2::ZERO,
            end_point: Vec2::new(10.0, 0.0),
            platforms: vec![
                RawPlatformComponent {
                    destroyable: true,
                    moving: false,
                    positions: vec![
                        Vec2::new(0.0, 6.0),
                        Vec2::new(10.0, 6.0),
                    ],
                    cycle_length: Some(4.0),
                    speed: Some(10.0),
                    respawn_length: 2.0,
                    shape: crate::components::platform::PlatformShape::cuboid(Vec2::new(20.0, 2.0)),
                },
                RawPlatformComponent {
                    destroyable: false,
                    moving: false,
                    positions: vec![
                        Vec2::new(0.0, 11.0)
                    ],
                    cycle_length: None,
                    speed: None,
                    respawn_length: 4.0,
                    shape: crate::components::platform::PlatformShape::cuboid(Vec2::new(40.0, 2.0))
                },
            ]
        };

        export_level_to_file(&level, "assets/levels/test_bh_wh.json")?;

        Ok(())
    }

    pub fn run(&mut self) -> Result<(), String> {
        self.load_textures()?;

        self.load_fonts()?;

        self.create_level()?;

        let level = import_level("assets/levels/test_bh_wh.json").map_err(|e| e.to_string())?;
       
        self.load_level(level)?;

        println!("renderer: {}", self.render_context.canvas.info().name);

        self.update_screen_size();

        //setup for dt and fps monitor
        let mut last_frame = Instant::now();
        let refresh = self.render_context.canvas.window()
            .display_mode().map(|m| m.refresh_rate).unwrap_or(60);
        let (mut frames, mut worst, mut timer) = (0u32, 0.0f32, 0.0f32);

        while self.running {
            
            let current_frame = Instant::now();

            let dt = current_frame.duration_since(last_frame).as_secs_f32();

            last_frame = current_frame;

            self.update_screen_size();

            self.update_platforms(dt);

            self.handle_input();
            self.update_player(dt);
            
            self.physics_world.step(dt);

            self.update_camera_pos();

            self.render().expect("Render Failed");

            self.debug_render()?;

            (frames, worst, timer) = self.update_fps(refresh, frames, worst, timer, dt)?;

            self.render_context.present();

        }

        Ok(())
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

    pub fn update_platforms(&mut self, dt: f32) {
        if let Some(player_id) = self.player_id {
            let player_index = self.index_of(player_id).unwrap();
            let player_form = self.entities[player_index]
                .player_component.as_ref()
                .unwrap()
                .form;
            let effector_handle = self.entities[player_index]
                .player_component.as_ref()
                .unwrap()
                .effector_sensor_handle;
                
            for entity in self.entities.iter_mut() {
                if let Some(platform_component) = &mut entity.platform_component {
                    platform_component.update(
                        dt,
                        &mut self.physics_world,
                        &effector_handle,
                        &player_form
                    );
                }
            }
        }
    }

    pub fn update_player(&mut self, dt: f32) {
        if let Some(player_id) = self.player_id {
            let player_index = self.index_of(player_id).unwrap();
            
            let platform_movement = self.entities[player_index]
                .player_component.as_ref()
                .and_then(|p| p.standing_on)
                .and_then(|handle| self.entities.iter()
                    .filter_map(|entity| entity.platform_component.as_ref())
                    .find(|p| p.collider_handle == handle))
                .map_or(Vec2::ZERO, |p| p.displacement);

            let platforms: Vec<_> = self.entities.iter()
                .filter_map(|e| e.platform_component.as_ref())
                .map(|p| p.collider_handle)
                .collect();

            let player = &mut self.entities[player_index];

            if let Some(pc) = player.player_component.as_mut() {
                let hitbox = pc.hitbox_collider_handle;
                for &handle in &platforms {
                    if Some(handle) == pc.standing_on { continue; } 
                    let platform = &self.physics_world.collider_set[handle];
                    let shape = self.physics_world.collider_set[hitbox].shape();
                    if let Ok(Some(c)) = rapier2d::parry::query::contact(
                        platform.position(), platform.shape(),
                        &pc.position, shape,
                        0.0,
                    ) {
                        if c.dist < 0.0 {
                            pc.position.translation += c.normal1 * (0.01 - c.dist);
                        }
                    }
                }
            }

            apply_player_inputs(player, dt);
            apply_player_movement(player, &mut self.physics_world, platform_movement, dt);
        }
    }

    pub fn update_camera_pos(&mut self) {
        let Some(pos) = self.player_id
            .and_then(|id| self.get_entity(id))
            .map(|e| e.player_component.as_ref().unwrap().position)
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
            entity.render(&mut self.render_context, &self.physics_world.collider_set)?;
        }

        Ok(())
    }

    pub fn debug_render(&mut self) -> Result<(), String> {
        if !self.debug_mode {
            return Ok(())
        }

        render_text_cached(
            &mut self.render_context,
            "fps",
            "ui_16",
            &self.fps_text,
            sdl2::pixels::Color::RGB(50, 255, 50),
            10.0,
            10.0,
        )?;

        render_hitbox(
            &self.physics_world,
            &mut self.render_context
        )?;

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

        if self.player_id == Some(id) {
            self.player_id = None;
        }
        Some(removed)
    }
}
