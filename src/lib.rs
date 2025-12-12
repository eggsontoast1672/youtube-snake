pub mod snake;

use macroquad::prelude::*;

pub const SCREEN_WIDTH_CELLS: u32 = 15;
pub const SCREEN_HEIGHT_CELLS: u32 = 15;
pub const CELL_SIZE_PIXELS: f32 = 40.0;
pub const SCREEN_WIDTH_PIXELS: f32 = SCREEN_WIDTH_CELLS as f32 * CELL_SIZE_PIXELS;
pub const SCREEN_HEIGHT_PIXELS: f32 = SCREEN_HEIGHT_CELLS as f32 * CELL_SIZE_PIXELS;

pub fn draw_grid() {
    const LINE_THICKNESS: f32 = 1.0;
    const LINE_COLOR: Color = DARKGRAY;

    for x in 0..SCREEN_WIDTH_CELLS {
        let x = x as f32 * CELL_SIZE_PIXELS;
        draw_line(x, 0.0, x, SCREEN_HEIGHT_PIXELS, LINE_THICKNESS, LINE_COLOR);
    }

    for y in 0..SCREEN_HEIGHT_CELLS {
        let y = y as f32 * CELL_SIZE_PIXELS;
        draw_line(0.0, y, SCREEN_WIDTH_PIXELS, y, LINE_THICKNESS, LINE_COLOR);
    }
}
