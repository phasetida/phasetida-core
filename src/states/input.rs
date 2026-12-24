use crate::{BLOCK_AREA_STATES, TOUCH_STATES};

/// Set a touch point as enabled
pub fn set_touch_down(id: usize, x: f32, y: f32) {
    TOUCH_STATES.with_borrow_mut(|it| {
        if let Some(touch) = it.get_mut(id) {
            touch.touch_down(x, y);
        }
    });
}

/// Move a touch point
pub fn set_touch_move(id: usize, x: f32, y: f32) {
    TOUCH_STATES.with_borrow_mut(|it| {
        if let Some(touch) = it.get_mut(id) {
            touch.touch_move(x, y);
        }
    });
}

/// Set a touch point as disabled
pub fn set_touch_up(id: usize) {
    TOUCH_STATES.with_borrow_mut(|it| {
        if let Some(touch) = it.get_mut(id) {
            touch.touch_up();
        }
    });
}

/// Clear the state of touch
pub fn clear_touch() {
    TOUCH_STATES.with_borrow_mut(|it| {
        for touch in it.iter_mut() {
            touch.enable = false;
        }
    });
}

pub fn tick_touches_in_block_area(ignore_block_area: bool) {
    TOUCH_STATES.with_borrow_mut(|it| {
        BLOCK_AREA_STATES.with_borrow(|block_areas| {
            for touch in it.iter_mut() {
                if ignore_block_area {
                    touch.touched_block_area = false;
                    continue;
                }
                touch.judge_in_block_area(block_areas);
            }
        });
    });
}
