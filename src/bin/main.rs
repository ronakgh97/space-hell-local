use clap::Parser;
use macroquad::prelude::*;
use space_hell::args::{ClientArgs, ClientCommands};
use space_hell::entities::player::{Player, Spaceship};
use space_hell::render::ui::draw_debug;
use space_hell::render::{load_player_texture, load_space_texture};
use space_hell::system::state::GameState;
use space_hell::{render_game, update_all_systems};
use uuid::Uuid;

#[macroquad::main(window_conf)]
async fn main() -> anyhow::Result<()> {
    let cli_args = ClientArgs::parse();

    match cli_args.command {
        Some(ClientCommands::Play { name }) => {
            let player_spaceship_texture = load_player_texture().await?;
            let space_background_texture = load_space_texture().await?;
            let spaceship = Spaceship::spawn_at(0.0, 0.0);
            let player = Player::new(Uuid::new_v4().as_u128(), &name, spaceship);
            let mut game_state = GameState::new(player);

            loop {
                let delta = get_frame_time();
                show_mouse(false);
                update_all_systems(&mut game_state, delta);
                render_game(
                    &game_state,
                    &space_background_texture,
                    &player_spaceship_texture,
                );
                draw_debug(&game_state);
                next_frame().await;
            }
        }
        None => draw_ascii().await,
    }
    Ok(())
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Hell Space".to_string(),
        window_width: 960,
        window_height: 800,
        sample_count: 4096,
        window_resizable: false,
        ..Default::default()
    }
}

async fn draw_ascii() {
    let ascii = "
 ▄▄▄▄▄▄▄                               ▄▄          ▄▄ ▄▄
█████▀▀▀                               ██          ██ ██
 ▀████▄  ████▄  ▀▀█▄ ▄████ ▄█▀█▄       ████▄ ▄█▀█▄ ██ ██
   ▀████ ██ ██ ▄█▀██ ██    ██▄█▀ ▀▀▀▀▀ ██ ██ ██▄█▀ ██ ██
███████▀ ████▀ ▀█▄██ ▀████ ▀█▄▄▄       ██ ██ ▀█▄▄▄ ██ ██
         ██
         ▀▀
    ";

    print!("{}", ascii);
}
