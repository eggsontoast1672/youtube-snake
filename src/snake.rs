use std::collections::VecDeque;

use macroquad::prelude::*;

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn from_key(key: KeyCode) -> Option<Self> {
        match key {
            KeyCode::Up => Some(Self::Up),
            KeyCode::Down => Some(Self::Down),
            KeyCode::Left => Some(Self::Left),
            KeyCode::Right => Some(Self::Right),
            _ => None,
        }
    }
}

pub struct Snake {
    body: VecDeque<UVec2>,
    direction: Direction,
}

impl Snake {
    pub fn init() -> Self {
        Self {
            body: VecDeque::from([UVec2::new(0, 0)]),
            direction: Direction::Right,
        }
    }

    pub fn process_input(&mut self) {
        let direction = get_last_key_pressed().and_then(Direction::from_key);
        if let Some(direction) = direction {
            self.direction = direction;
        }
    }

    pub fn r#move(&mut self) {
        let old_head = self.body.front().unwrap();
        let new_head = match self.direction {
            Direction::Up => old_head.with_y(old_head.y - 1),
            Direction::Down => old_head.with_y(old_head.y + 1),
            Direction::Left => old_head.with_x(old_head.x - 1),
            Direction::Right => old_head.with_x(old_head.x + 1),
        };

        self.body.pop_back().unwrap();
        self.body.push_front(new_head);
    }

    pub fn draw(&self) {
        for segment in &self.body {
            draw_rectangle(
                segment.x as f32 * crate::CELL_SIZE_PIXELS,
                segment.y as f32 * crate::CELL_SIZE_PIXELS,
                crate::CELL_SIZE_PIXELS,
                crate::CELL_SIZE_PIXELS,
                GREEN,
            );
        }
    }
}
