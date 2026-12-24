use geo::{Contains, Coord};

use crate::states::block_area::{BlockAreaData, BlockAreaTimeState};

pub struct TouchInfo {
    pub enable: bool,
    pub x: f32,
    pub y: f32,
    pub tap_valid: bool,
    pub init_x: f32,
    pub init_y: f32,
    pub touched_block_area: bool,
}

impl Default for TouchInfo {
    fn default() -> Self {
        Self {
            enable: false,
            x: 0.0,
            y: 0.0,
            tap_valid: true,
            init_x: 0.0,
            init_y: 0.0,
            touched_block_area: false,
        }
    }
}

impl TouchInfo {
    pub const fn can_use(&self) -> bool {
        self.enable && !self.touched_block_area
    }

    pub fn length(&self) -> f32 {
        (self.x - self.init_x).hypot(self.y - self.init_y)
    }

    pub const fn reset_length(&mut self) {
        self.init_x = self.x;
        self.init_y = self.y;
    }

    pub const fn touch_down(&mut self, x: f32, y: f32) {
        self.enable = true;
        self.tap_valid = true;
        self.init_x = x;
        self.init_y = y;
        self.touch_move(x, y);
    }

    pub const fn touch_move(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }

    pub const fn touch_up(&mut self) {
        self.enable = false;
        self.touched_block_area = false;
    }

    pub fn judge_in_block_area(&mut self, block_areas: &[BlockAreaData]) {
        if !self.touched_block_area {
            self.touched_block_area = block_areas.iter().any(|it| {
                it.state.time_state == BlockAreaTimeState::Active
                    && it.state.polygon.contains(&Coord {
                        x: f64::from(self.x),
                        y: f64::from(self.y),
                    })
            });
        }
    }
}
