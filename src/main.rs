use std::default;

use ::rand::Rng;
use macroquad::prelude::*;

enum StateGame {
    Menu,
    Ingame,
}
#[macroquad::main("Demineur")]

async fn main() {
    let mut state = StateGame::Menu;
    let mut map: [[bool; 10]; 10] = [[false; 10]; 10];
    let mine:Texture2D = load_texture("assets/mine.png").await.unwrap();
    let cache:Texture2D = load_texture("assets/cachee.png").await.unwrap();
    loop {
        request_new_screen_size(800., 800.);
        match state {
            StateGame::Menu =>{
            clear_background(GRAY);
            draw_rectangle(screen_width() / 2.0 - screen_width() / 10.0 ,screen_height() /2.0 - screen_height() / 10.0  , screen_width() / 5.0 , screen_height() /5.0, YELLOW);
            draw_rectangle(screen_width() / 2.0 - screen_width() / 10.0 ,screen_height() /2.0 + screen_height() / 5.0  , screen_width() / 5.0 , screen_height() /5.0, YELLOW);
            if screen_height() < screen_width(){
                draw_text("click here to play :", screen_width() / 2.0 - screen_width() /15.0, screen_height()/ 2.0 - screen_height() /15.0 *0.3 , screen_height() / 50.0, DARKGRAY);
                draw_text("Quitter             ", screen_width() / 2.0 - screen_width() / 15.0, screen_height() / 2.0 + screen_height() * 0.3, screen_height() / 50.0, DARKGRAY);
            }
            else{
                draw_text("click here to play :", screen_width() / 2.0 - screen_width() /15.0, screen_height()/ 2.0 - screen_height() /15.0 *0.3 , screen_width() / 50.0, DARKGRAY);
                draw_text("Quitter             ", screen_width() / 2.0 - screen_width() / 15.0, screen_height() / 2.0 + screen_height() * 0.3, screen_width() / 50.0, DARKGRAY);
            }
            let (mx, my) = mouse_position();
            if mx > (screen_width() / 2.0 - screen_width() / 10.00 ) && mx < ( (screen_width() / 2.0 - screen_width() / 10.00 ) + screen_width() / 5.0) && my > (screen_height() / 2.0 - screen_height() / 10.00 ) && my < ( (screen_height() / 2.0 - screen_height() / 10.00 ) + screen_height() / 5.0){
                if is_mouse_button_pressed(MouseButton::Left) {
                    map = new_map::<10,10>(15);
                    state = StateGame::Ingame;
                }
            }
            else if mx > (screen_width() / 2.0 - screen_width() / 10.0) && mx < ((screen_width() / 2.0 - screen_width() / 10.0) + screen_width() / 5.0) && my > (screen_height() / 2.0 + screen_height() / 5.0) && my < (screen_height() / 2.0 + (screen_height() / 5.0) * 2.0) {
                if is_mouse_button_pressed(MouseButton::Left) {
                    println!("vous avez quittez");
                    break; 
                }
            }
            }
            StateGame::Ingame =>{
                for i in 0..10{
                    for j in 0..10{
                        if map[i][j]{
                            //draw_texture(&mine, (40*i) as f32 + 0., (40 * j) as f32 +0., WHITE);
                            draw_texture_ex(
                                &mine,
                                (screen_width() / 10.0 )* i as f32, 
                                (screen_height() / 10.0)* j as f32,
                                WHITE,
                                DrawTextureParams {
                                    dest_size: Some(vec2(screen_height() / 10.0, screen_width() /10.0)),
                                    flip_y :true,
                                    ..Default::default()
                                },
                            )
                        }
                        else{
                            //draw_texture(&cache, (40*i) as f32 + 0., (40 * j) as f32 +0., WHITE);
                            draw_texture_ex(
                                &cache,
                                (screen_width() / 10.0 )* i as f32, 
                                (screen_height() / 10.0)* j as f32,
                                WHITE,
                                DrawTextureParams {
                                    dest_size: Some(vec2(screen_height() / 10.0, screen_width() /10.0)),
                                    flip_y :true,
                                    ..Default::default()
                                },
                            );
                        }
                    }
                }
            }
            };
        next_frame().await;
    }
}



fn new_map<const X: usize, const Y:usize>(nbbombe: u16) ->[ [bool; X]; Y] {
    let mut map =[[false ; X];Y];
    let mut count =0;
    while nbbombe - count > 0{
        let rx = ::rand::rng().random_range(0..X);
        let ry = ::rand::rng().random_range(0..Y);
        if map[ry][rx] != true{
            map[ry][rx] = true;
            count += 1;
        }
    }
    map
}
