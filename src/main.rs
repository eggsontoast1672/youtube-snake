use macroquad::prelude::*;

use snake_game;
use snake_game::snake::Snake;

fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: snake_game::SCREEN_WIDTH_PIXELS as i32,
        window_height: snake_game::SCREEN_HEIGHT_PIXELS as i32,
        window_resizable: false,
        ..Default::default()
    }
}

const TARGET_FRAME_TIME: f32 = 1.0 / 10.0;

#[macroquad::main(window_conf)]
async fn main() {
    let mut snake = Snake::init();
    let mut frame_timer = 0.0;

    loop {
        snake.process_input();

        // Update
        frame_timer += get_frame_time();
        if frame_timer >= TARGET_FRAME_TIME {
            snake.r#move();
            frame_timer = 0.0;
        }

        // Draw
        clear_background(BLACK);
        snake_game::draw_grid();
        snake.draw();
        next_frame().await;
    }
}
