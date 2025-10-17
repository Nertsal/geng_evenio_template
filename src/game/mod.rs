use crate::prelude::*;

pub struct Game {
    context: Context,
    world: World,
}

impl Game {
    pub fn new(context: Context) -> Self {
        let mut game = Self {
            context,
            world: World::new(),
        };
        game.init();
        game
    }

    fn init(&mut self) {
        crate::model::init(&mut self.world);
        crate::render::init(&mut self.world);
    }
}

impl geng::State for Game {
    fn update(&mut self, delta_time: f64) {
        let delta_time = R32::new(delta_time as f32);
        self.world.send(crate::model::Update { delta_time });
    }

    fn fixed_update(&mut self, delta_time: f64) {
        let delta_time = R32::new(delta_time as f32);
        self.world.send(crate::model::FixedUpdate { delta_time });
    }

    fn draw(&mut self, framebuffer: &mut ugli::Framebuffer) {
        ugli::clear(framebuffer, Some(Rgba::BLACK), None, None);
        self.world.send(crate::render::Draw { framebuffer });
    }
}
