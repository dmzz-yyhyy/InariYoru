use std::sync::Arc;
use kovi::{Message, PluginBuilder as plugin, RuntimeBot};
use kovi::log::info;
use crate::event::member_join_group_event::{MemberJoinGroupEvent};

pub fn main(bot: Arc<RuntimeBot>) {
    message();
    new_member(bot)
}

fn message() {
    plugin::on_group_msg(|event| async move {
        if event.group_id != 662735370 && event.group_id != 867785526 { return; }
        if event.borrow_text().is_none() { return; }
        let text = event.borrow_text().unwrap();
        if text == "QA" {
            let message = Message::new()
                .add_reply(event.message_id)
                .add_text("Q1: 为什么显示软件离线中?\n")
                .add_text("A1: 请先尝试使用最新版本, 如果不行的话大概率是网络环境的问题, 本狐也没什么办法的 ＞﹏＜\n")
                .add_text("Q2: 为什么显示软件搜索某些书加载不出来?\n")
                .add_text("A2: 这些书本很可能是版权书籍, 在wenku8网站上无法阅读, 导致软件无法显示其内容\n")
                .add_text("Q3: 如何参与开发内测?\n")
                .add_text("A3: 添加群聊1084393553, 并正确回答问题即可, 内测群内有特供数据源与最新的软件版本。 当然所有开发版本也可在Github CI处获取\n")
                .add_text("Q4: 如何提建议?\n")
                .add_text("A4: 杂鱼夜鱼大人有健忘症, 本狐强烈建议提交至Github Issue区噢\n")
                .add_text("Q5: 如何寻求建议?\n")
                .add_text("A5: 寻求建议时建议附上软件版本与截图, 录屏与日志, 这样可以帮助开发组更快的捉虫\n")
                .add_text("Q6: 群主可以调教吗?\n")
                .add_text("A6: 本狐什么都不知道噢~\n");
            event.reply(message);
            return;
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