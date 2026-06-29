use std::sync::Arc;
use arc_swap::ArcSwap;
use kovi::{Message, PluginBuilder as plugin, RuntimeBot};
use crate::config::{load_config, InariYoruConfig};

pub fn main(_bot: Arc<RuntimeBot>, config: Arc<ArcSwap<InariYoruConfig>>) {
    plugin::on_admin_msg(move |event| {
        let config_arc_swap = Arc::clone(&config);
        async move {
            if !event.message.to_human_string().starts_with("/") { return; }

            let command = event.message.to_human_string().replacen("/", "", 1);
            if command == "reload" {
                if let Ok(config) = load_config()
                    .inspect_err(|err| {
                        Message::new()
                            .add_text("重载配置文件失败")
                            .add_text(err.to_string());
                    }) {
                    config_arc_swap.store(Arc::new(config));
                    event.reply(Message::new().add_text("已重载配置文件"))
                }
            }
        }
    })
}