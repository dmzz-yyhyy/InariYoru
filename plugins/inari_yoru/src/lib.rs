use crate::config::load_config;
use arc_swap::ArcSwap;
use kovi::PluginBuilder;
use std::sync::Arc;

mod light_noble_group;
mod command;
pub mod event;
mod config;

#[kovi::plugin]
async fn inari_yoru_main() {
    let bot = PluginBuilder::get_runtime_bot();
    let config = Arc::new(ArcSwap::from_pointee(load_config().expect("Failed to load config")));
    light_noble_group::main(bot.clone(), config.clone());
    command::command::main(bot.clone(), config.clone());
}