use macroquad::prelude::*;
use std::process::exit;


enum StateGame {
    Menu,
    Ingame,
}
#[macroquad::main("Demineur")]

async fn main() {
    let mut state = StateGame::Menu;
    loop {
        match state {
            StateGame::Menu =>{
            clear_background(GRAY);
            draw_rectangle(screen_width() / 2.0 - screen_width() / 10.0 ,screen_height() /2.0 - screen_height() / 10.0  , screen_width() / 5.0 , screen_height() /5.0, YELLOW);
            draw_text("click here to play :", screen_width() / 2.0 - screen_width() /15.0, screen_height()/ 2.0 - screen_height() /15.0, screen_height() / 50.0, DARKGRAY);
            let (mx, my) = mouse_position();
            if mx > (screen_width() / 2.0 - screen_width() / 10.00 ) && mx < ( (screen_width() / 2.0 - screen_width() / 10.00 ) + screen_width() / 5.0) && my > (screen_height() / 2.0 - screen_height() / 10.00 ) && my < ( (screen_height() / 2.0 - screen_height() / 10.00 ) + screen_height() / 5.0){
                if is_mouse_button_pressed(MouseButton::Left) {
                    state = StateGame::Ingame;
                }
            }
            }
            StateGame::Ingame =>{
            clear_background(BLUE);
            }
            };
        next_frame().await
        }
}