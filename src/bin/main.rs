use clap::Parser;
use macroquad::input::{KeyCode, is_key_pressed, show_mouse};
use macroquad::time::get_frame_time;
use macroquad::window::{Conf, next_frame, set_fullscreen};
use space_hell::args::{ClientArgs, ClientCommands};
use space_hell::entities::player::{Player, Spaceship};
use space_hell::render::ui::draw_debug;
use space_hell::render::{load_player_texture, load_smoke_texture};
use space_hell::system::procedural::ProceduralSpace;
use space_hell::system::state::GameState;
use space_hell::{render_game, update_all_systems};
use uuid::Uuid;

#[macroquad::main(window_conf)]
async fn main() -> anyhow::Result<()> {
    let cli_args = ClientArgs::parse();

    use ::rand::RngExt;
    let mut rng = rand::rng();

    match cli_args.command {
        Some(ClientCommands::Play {
            name,
            world_seed,
            fullscreen,
        }) => {
            let player_spaceship_texture = load_player_texture().await?;
            let smoke_texture = load_smoke_texture().await?;

            let uuid = Uuid::new_v4().as_u128();
            let random: u64 = rng.random_range(0..1024);

            let seed = world_seed.unwrap_or(random);
            let procedural = ProceduralSpace::new(seed, 4096.0);
            let spaceship = Spaceship::random_spawn(128.0, 128.0);
            let player = Player::new(uuid, &name, spaceship);
            let mut game_state = GameState::new(player, procedural);

            set_fullscreen(fullscreen);

            loop {
                let delta = get_frame_time();
                show_mouse(false);
                update_all_systems(&mut game_state, delta);
                render_game(
                    &game_state,
                    &player_spaceship_texture,
                    Option::from(&smoke_texture),
                );
                draw_debug(&game_state);

                if is_key_pressed(KeyCode::Escape) {
                    break;
                }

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
        window_height: 800,
        window_width: 960,
        sample_count: 4096,
        window_resizable: false,
        fullscreen: false,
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
