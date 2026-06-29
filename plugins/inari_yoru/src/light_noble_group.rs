use std::sync::Arc;
use arc_swap::ArcSwap;
use kovi::{Message, PluginBuilder as plugin, RuntimeBot};
use kovi::log::info;
use crate::config::InariYoruConfig;
use crate::event::member_join_group_event::{MemberJoinGroupEvent};

pub fn main(bot: Arc<RuntimeBot>, config: Arc<ArcSwap<InariYoruConfig>>) {
    message(config);
    new_member(bot)
}

fn message(config: Arc<ArcSwap<InariYoruConfig>>) {
    plugin::on_group_msg(move |event| {
        let config = Arc::clone(&config);
        async move {
            if !config.load().qq_groups.iter().any(|id| event.group_id == *id) { return; }
            let Some(text) = event.borrow_text() else { return; };
            if text == "QA" {
                let config = config.load();
                let qa_list = &config.qa;
                let mut qa_text = String::new();
                let mut index = 1;
                for qa in qa_list {
                    if index != 1 {
                        qa_text.push_str("\n");
                    }
                    qa.get(0)
                        .inspect(|text| {
                            qa_text.push_str("Q");
                            qa_text.push_str(index.to_string().as_str());
                            qa_text.push_str(":");
                            qa_text.push_str(&text)
                        });
                    qa_text.push_str("\n");
                    qa.get(1)
                        .inspect(|text| {
                            qa_text.push_str("A");
                            qa_text.push_str(index.to_string().as_str());
                            qa_text.push_str(":");
                            qa_text.push_str(text);
                        });
                    index += 1;
                }
                let message = Message::new()
                    .add_reply(event.message_id)
                    .add_text(qa_text);
                event.reply(message);
                return;
            }
        }
    });
}

fn new_member(bot: Arc<RuntimeBot>) {
    plugin::on::<MemberJoinGroupEvent, _>(move |event| {
        let bot = bot.clone();
        async move {
            info!("MemberJoinGroupEvent: {:?}", event);
            if event.group_id != 662735370 && event.group_id != 867785526 { return; }
            let message = Message::new()
                .add_at(event.user_id.to_string().as_str())
                .add_text(" 主人, 欢迎来到Light Novel! 我是狐娘「稻荷夜」, 发送「QA」以获得常见问题解答呦~");
            let bot = bot.clone();
            bot.send_group_msg(event.group_id, message);
        }
    });
}