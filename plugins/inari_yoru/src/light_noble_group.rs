use std::sync::Arc;
use kovi::{Message, PluginBuilder as plugin, RuntimeBot};
use kovi::log::info;
use crate::event::member_join_group_event::{MemberJoinGroupEvent};

pub fn main(bot: Arc<RuntimeBot>, qa: String) {
    message(qa);
    new_member(bot)
}

fn message(qa: String) {
    plugin::on_group_msg(move |event| {
        let qa = qa.clone();
        async move {
            if event.group_id != 662735370 && event.group_id != 867785526 { return; }
            if event.borrow_text().is_none() { return; }
            let text = event.borrow_text().unwrap();
            if text == "QA" {
                let message = Message::new()
                    .add_reply(event.message_id)
                    .add_text(qa);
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