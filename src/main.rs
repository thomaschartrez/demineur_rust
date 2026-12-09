use std::default;

use ::rand::Rng;
use macroquad::prelude::*;

enum StateGame {
    Menu,
    Ingame,
    Lost,
    Win,
}
#[derive(Clone, Copy)]
struct Case{
    bombe:bool,
    flag:bool,
    cache:bool,
    bombeproche:u8,
}
#[macroquad::main("Demineur")]

async fn main() {
    let mut state = StateGame::Menu;
    let mut map: [[Case; 10]; 10] = [[Case{bombe: false, flag:false, cache: true, bombeproche: 0}; 10]; 10];
    let reveal1:Texture2D = load_texture("assets/1.png").await.unwrap();
    let reveal2:Texture2D = load_texture("assets/2.png").await.unwrap();
    let reveal3:Texture2D = load_texture("assets/3.png").await.unwrap();
    let reveal4:Texture2D = load_texture("assets/4.png").await.unwrap();
    let reveal5:Texture2D = load_texture("assets/5.png").await.unwrap();
    let reveal6:Texture2D = load_texture("assets/6.png").await.unwrap();
    let reveal7:Texture2D = load_texture("assets/7.png").await.unwrap();
    let reveal8:Texture2D = load_texture("assets/8.png").await.unwrap();
    let mine:Texture2D = load_texture("assets/mine.png").await.unwrap();
    let reveal:Texture2D = load_texture("assets/vide.png").await.unwrap();
    let cache:Texture2D = load_texture("assets/cachee.png").await.unwrap();
    let flag:Texture2D = load_texture("assets/drapeau.png").await.unwrap();
    request_new_screen_size(800., 800.);



    loop {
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
                    if is_mouse_button_released(MouseButton::Left) {
                        map = new_map::<10,10>(15);
                        state = StateGame::Ingame;
                    }
                }
                else if mx > (screen_width() / 2.0 - screen_width() / 10.0) && mx < ((screen_width() / 2.0 - screen_width() / 10.0) + screen_width() / 5.0) && my > (screen_height() / 2.0 + screen_height() / 5.0) && my < (screen_height() / 2.0 + (screen_height() / 5.0) * 2.0) {
                    if is_mouse_button_released(MouseButton::Left) {
                        break; 
                    }
                }
            }
            StateGame::Ingame =>{
                for i in 0..10{
                    for j in 0..10{
                        if map[i][j].cache{
                            print_texture(cache.clone(),i,j);
                            if map[i][j].flag{
                                print_texture(flag.clone(),i,j);
                            }
                    }
                    else {
                        if map[i][j].bombe{
                            print_texture(mine.clone(), i, j);
                            state = StateGame::Lost;
                        }
                        else if map[i][j].bombeproche >0{
                            match map[i][j].bombeproche{
                                1=>{
                                    print_texture(reveal1.clone(), i, j);
                                }
                                2=>{
                                    print_texture(reveal2.clone(), i, j);
                                }
                                3=>{
                                    print_texture(reveal3.clone(), i, j);
                                }
                                4=>{
                                    print_texture(reveal4.clone(), i, j);
                                }
                                5=>{
                                    print_texture(reveal5.clone(), i, j);
                                }
                                6=>{
                                    print_texture(reveal6.clone(), i, j);
                                }
                                7=>{
                                    print_texture(reveal7.clone(), i, j);
                                }
                                _=>{
                                    print_texture(reveal8.clone(), i, j);
                                }
                            }
                        }
                        else{
                            print_texture(reveal.clone(), i, j);
                        }
                    }
                }
            }
            let (mx, my) = mouse_position();
            let mut screen= screen_width();
            let mut diff_width = 0.;
            let mut diff_height = (screen_height() - screen_width()) / 2.;
            if screen_width() > screen_height(){
                diff_width = (screen_width() - screen_height()) / 2.;
                diff_height = 0.;
                screen= screen_height();
            }
            if is_mouse_button_released(MouseButton::Left){
                if mx - diff_width > 0. && mx < screen +diff_width && my - diff_height > 0. && my < screen + diff_height{
                    let j =((mx - diff_width) / (screen / 10.0 )) as usize;
                    let i = ((my -diff_height) / (screen / 10.0 )) as usize ;
                    map = reveal_map::<10,10>(map, j, i);
                    if count_if_fished(map,10, 10){
                       state =StateGame::Win;
                    }
                }
            }
            if is_mouse_button_released(MouseButton::Right){
                let j =((mx - diff_width) / (screen / 10.0 )) as usize;
                let i = ((my -diff_height) / (screen / 10.0 )) as usize ;
                if mx - diff_width > 0. && mx < screen +diff_width && my - diff_height > 0. && my < screen + diff_height{
                    if map[j] [i].flag == true{
                        map[j] [i].flag = false;
                    }
                    else{
                        map[j] [i].flag = true;
                    }
                }
            }

        }
        StateGame::Lost =>{
            for i in 0..10{
                for j in 0..10{
                        if map[i][j].bombe{
                            print_texture(mine.clone(), i, j);
                        }
                        else if map[i][j].cache {
                            print_texture(cache.clone(), i, j);
                        }
                        else{
                            print_texture(reveal.clone(), i, j);
                        }
                }
            }
            draw_text("click to go back to menu :", screen_width() / 2.0 - screen_width() /5.0, screen_height()/ 2.0 - screen_height() /5.0 *0.3 , screen_height() / 20.0, BLACK);
            if is_mouse_button_released(MouseButton::Left){
                state =StateGame::Menu;
            }
        }
        StateGame::Win =>{
            clear_background(GRAY);
            draw_text("YOU WIN click to go back to menu  :", screen_width() / 2.0 - screen_width() /5.0, screen_height()/ 2.0 - screen_height() /5.0 *0.3 , screen_height() / 20.0, BLACK);
            if is_mouse_button_released(MouseButton::Left){
                state =StateGame::Menu;
            }
        }
        };
        next_frame().await;
    }
}


fn print_texture(texture:Texture2D, i:usize, j:usize){
    if screen_width()> screen_height(){
        draw_texture_ex(
            &texture,
            (screen_height() / 10.0 )* i as f32 + (screen_width() - screen_height()) / 2.0,
            (screen_height() / 10.0)* j as f32 ,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_height() / 10.0, screen_height() /10.0)),
                ..Default::default()
            },
        );
    }
    else{
        draw_texture_ex(
            &texture,
            (screen_width() / 10.0 )* i as f32, 
            (screen_width() / 10.0)* j as f32 + (screen_height() - screen_width()) / 2.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(screen_width() / 10.0, screen_width() /10.0)),
                ..Default::default()
            },
        );
    }   
}

fn count_if_fished(map: [ [Case; 10]; 10], jj:usize, ii:usize)-> bool{
    let mut count: u16 = 0;
    for i in 0..jj{
        for j in 0..ii{
            if map[i][j].cache == false{
                count +=1;
            }
        }
    }
    if count == 85{
        return true;
    }
    false
}


fn reveal_map<const X: usize, const Y:usize>(mut map: [ [Case; X]; Y], j:usize, i:usize) ->[ [Case; X]; Y] {
    map[  j ] [  i].cache = false;
    if map[  j ] [  i].bombeproche ==0{
            if i != 0 && j !=0 && map[j -1][i - 1].cache{
                map = reveal_map(map, j -1, i -1);
            }
            if j !=0 && map[j -1][i].cache{
                map = reveal_map(map, j -1, i);
            }
            if i < X-1 && j !=0 && map[j -1][i + 1].cache{
                map = reveal_map(map, j -1, i + 1);
            }
            if i < X-1 && map[j][i +1].cache{
                map = reveal_map(map, j , i + 1);
            }
            if i < X-1 && j < Y-1 && map[j +1][i + 1].cache{
                map = reveal_map(map, j + 1 , i + 1);
            }
            if j < Y-1 && map[j + 1][i].cache{
                map = reveal_map(map, j + 1 , i );
            }
            if i != 0 && j < Y-1 && map[j +1][i - 1].cache{
                map = reveal_map(map, j + 1 , i - 1 );
            }
            if i != 0 &&  map[j][i - 1].cache{
                map = reveal_map(map, j  , i - 1 );
            }
        }
    map
}

fn new_map<const X: usize, const Y:usize>(nbbombe: u16) ->[ [Case; X]; Y] {
    let mut map = [[Case{ bombe : false, flag :false,cache:  true, bombeproche:0} ; X];Y];
    let mut count =0;
    while nbbombe - count > 0{
        let rx = ::rand::rng().random_range(0..X);
        let ry = ::rand::rng().random_range(0..Y);
        if map[ry][rx].bombe != true{
            map[ry][rx].bombe = true;
            count += 1;
        }
    }
    for j in 0..Y{
        for i in 0..X{
            if i != 0 && j !=0 && map[j -1][i - 1].bombe{
                map[j][i].bombeproche +=1;
            }
            if j !=0 && map[j -1][i].bombe{
                map[j][i].bombeproche +=1;
            }
            if i < X-1 && j !=0 && map[j -1][i + 1].bombe{
                map[j][i].bombeproche +=1;
            }
            if i < X-1 && map[j][i +1].bombe{
                map[j][i].bombeproche +=1;
            }
            if i < X-1 && j < Y-1 && map[j +1][i + 1].bombe{
                map[j][i].bombeproche +=1;
            }
            if j < Y-1 && map[j + 1][i].bombe{
                map[j][i].bombeproche +=1;
            }
            if i != 0 && j < Y-1 && map[j +1][i - 1].bombe{
                map[j][i].bombeproche +=1;
            }
            if i != 0 &&  map[j][i - 1].bombe{
                map[j][i].bombeproche +=1;
            }
        }       
    }
    map
}
