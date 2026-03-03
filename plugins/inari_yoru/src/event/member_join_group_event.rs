use kovi::bot::BotInformation;
use kovi::error::EventBuildError;
use kovi::event::{Event, InternalEvent, PostType};
use kovi::serde_json::Value;
use kovi::tokio::sync::mpsc;
use kovi::types::ApiAndOneshot;
use kovi::serde_json;

#[derive(Clone, Debug, PartialEq)]
pub enum MemberJoinGroupSubType {
    APPROVE,
    INVITE
}

#[derive(Debug, Clone)]
pub struct MemberJoinGroupEvent {
    pub time: i64,
    pub self_id: i64,
    pub post_type: PostType,
    pub notice_type: String,
    pub sub_type: MemberJoinGroupSubType,
    pub group_id: i64,
    pub operator_id: i64,
    pub user_id: i64
}

impl Event for MemberJoinGroupEvent {
    fn de(
        event: &InternalEvent,
        _: &BotInformation,
        _: &mpsc::Sender<ApiAndOneshot>,
    ) -> Option<Self> {
        let InternalEvent::OneBotEvent(json_str) = event else {
            return None;
        };
        let value = serde_json::from_str::<Value>(json_str).map_err(|e| EventBuildError::ParseError(e.to_string()));
        if value.is_err() { return None; }
        if !serde_json::from_str::<Value>(json_str)
            .map_err(|e| EventBuildError::ParseError(e.to_string()))
            .ok()
            .and_then(|v|
                v.get("notice_type")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .map(|str| str != "group_increase")
            )? { return None; }

        Self::new(json_str).ok()
    }
}

impl MemberJoinGroupEvent {
    pub(crate) fn new(msg: &str) -> Result<MemberJoinGroupEvent, EventBuildError> {
        let temp: Value =
            serde_json::from_str(msg).map_err(|e| EventBuildError::ParseError(e.to_string()))?;
        let time = temp
            .get("time")
            .and_then(Value::as_i64)
            .ok_or(EventBuildError::ParseError("time".to_string()))?;
        let self_id = temp
            .get("self_id")
            .and_then(Value::as_i64)
            .ok_or(EventBuildError::ParseError("self_id".to_string()))?;
        let post_type = temp
            .get("post_type")
            .and_then(|v| serde_json::from_value::<PostType>(v.clone()).ok())
            .ok_or(EventBuildError::ParseError("Invalid post_type".to_string()))?;
        let notice_type = temp
            .get("notice_type")
            .and_then(Value::as_str)
            .map(String::from)
            .ok_or(EventBuildError::ParseError("notice_type".to_string()))?;
        let sub_type = temp
            .get("sub_type")
            .and_then(Value::as_str)
            .and_then(|text| {
                match text.as_ref() {
                    "approve" => Some(MemberJoinGroupSubType::APPROVE),
                    "invite" => Some(MemberJoinGroupSubType::INVITE),
                    _ => None,
                }
            })
            .ok_or(EventBuildError::ParseError("sub_type".to_string()))?;
        let group_id = temp
            .get("group_id")
            .and_then(Value::as_i64)
            .ok_or(EventBuildError::ParseError("group_id".to_string()))?;
        let operator_id = temp
            .get("operator_id")
            .and_then(Value::as_i64)
            .ok_or(EventBuildError::ParseError("operator_id".to_string()))?;
        let user_id = temp
            .get("user_id")
            .and_then(Value::as_i64)
            .ok_or(EventBuildError::ParseError("user_id".to_string()))?;
        Ok(MemberJoinGroupEvent {
            time,
            self_id,
            post_type,
            notice_type,
            sub_type,
            group_id,
            operator_id,
            user_id
        })
    }
}