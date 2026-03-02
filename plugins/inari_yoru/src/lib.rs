use kovi::PluginBuilder;

mod light_noble_group;
pub mod event;

#[kovi::plugin]
async fn inari_yoru_main() {
    let bot = PluginBuilder::get_runtime_bot();
    light_noble_group::main(bot);
}