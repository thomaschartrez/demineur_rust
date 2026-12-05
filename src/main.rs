use macroquad::prelude::*;
use std::process::exit;

#[macroquad::main("Demineur")]

async fn main() {
    loop {
        clear_background(GRAY);
        draw_rectangle(screen_width() / 2.0 - screen_width() / 10.0 ,screen_height() /2.0 - screen_height() / 10.0  , screen_width() / 5.0 , screen_height() /5.0, YELLOW);
        draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
        draw_text("click here to play :", screen_width() / 2.0 - screen_width() /15.0, screen_height()/ 2.0 - screen_height() /15.0, screen_height() / 50.0, DARKGRAY);
        let (mx, my) = mouse_position();
        if mx > (screen_width() / 2.0 - screen_width() / 10.00 ) && mx < ( (screen_width() / 2.0 - screen_width() / 10.00 ) + screen_width() / 5.0) && my > (screen_height() / 2.0 - screen_height() / 10.00 ) && my < ( (screen_height() / 2.0 - screen_height() / 10.00 ) + screen_height() / 5.0){
            if is_mouse_button_pressed(MouseButton::Left) {
            exit(0);
            }
        }
        next_frame().await
    }
}