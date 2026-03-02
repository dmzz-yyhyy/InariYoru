use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::Path;
use kovi::log::error;
use kovi::PluginBuilder;

mod light_noble_group;
mod command;
pub mod event;

#[kovi::plugin]
async fn inari_yoru_main() {
    let bot = PluginBuilder::get_runtime_bot();
    let qa_path ="qa.txt";
    if !Path::new(qa_path).exists() {
        if File::create(qa_path).is_err() {
            error!("Failed to create qa.txt");
        }
    }

    let qa = OpenOptions::new()
        .read(true)
        .open(qa_path)
        .and_then(|mut file| {
            let mut buffer = String::new();
            let r = file.read_to_string(&mut buffer);
            if r.is_err() {
                return Err(r.unwrap_err());
            }
            Ok(buffer)
        })
        .unwrap_or(String::from("QA内容文件丢失"));
    light_noble_group::main(bot.clone(), qa);
    command::command::main(bot.clone())
}