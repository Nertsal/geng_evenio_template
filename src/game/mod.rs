use crate::context::*;

use geng::prelude::*;

pub struct Game {
    context: Context,
}

impl Game {
    pub fn new(context: Context) -> Self {
        Self { context }
    }
}

impl geng::State for Game {
    fn draw(&mut self, framebuffer: &mut ugli::Framebuffer) {
        ugli::clear(framebuffer, Some(Rgba::BLACK), None, None);
    }
}
