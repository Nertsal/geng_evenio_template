mod assets;
mod context;
mod game;
mod model;
mod prelude;
mod render;

use crate::{assets::Assets, context::Context};

use geng::prelude::*;

const FIXED_FPS: f64 = 60.0;

#[derive(clap::Parser)]
struct Args {
    log: Option<String>,
    #[clap(flatten)]
    geng: geng::CliArgs,
}

fn main() {
    let args: Args = batbox::cli::parse();

    let mut builder = logger::builder();
    builder
        .filter_level(
            if let Some(level) = args.log.as_deref().or(option_env!("LOG")) {
                match level {
                    "trace" => log::LevelFilter::Trace,
                    "debug" => log::LevelFilter::Debug,
                    "info" => log::LevelFilter::Info,
                    "warn" => log::LevelFilter::Warn,
                    "error" => log::LevelFilter::Error,
                    "off" => log::LevelFilter::Off,
                    _ => panic!("invalid log level string"),
                }
            } else if cfg!(debug_assertions) {
                log::LevelFilter::Debug
            } else {
                log::LevelFilter::Info
            },
        )
        .filter_module("calloop", log::LevelFilter::Debug);
    logger::init_with(builder).expect("failed to init logger");

    geng::setup_panic_handler();

    let mut options = geng::ContextOptions::default();
    options.window.title = "Geng App".to_string();
    options.window.antialias = false;
    options.fixed_delta_time = 1.0 / FIXED_FPS;
    options.with_cli(&args.geng);

    Geng::run_with(&options, move |geng| async move {
        if let Err(err) = geng_main(geng, args).await {
            log::error!("{err:?}");
        }
    });
}

async fn geng_main(geng: Geng, _args: Args) -> anyhow::Result<()> {
    let assets: Assets =
        geng::asset::Load::load(geng.asset_manager(), &run_dir().join("assets"), &()).await?;

    let assets = Rc::new(assets);
    let context = Context::new(geng.clone(), assets);
    let state = game::Game::new(context);
    geng.run_state(state).await;

    Ok(())
}
