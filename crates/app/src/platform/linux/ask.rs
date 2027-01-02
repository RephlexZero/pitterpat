use crate::news::Question;
use std::collections::HashMap;
use zbus::Variant;
use zbus::export::ordered_stream::OrderedStreamExt;

const SERVICE: &str = "org.freedesktop.Notifications";
const PATH: &str = "/org/freedesktop/Notifications";

pub fn ask(question: &Question) -> Option<bool> {
    zruntime::block_on(notify(question)).unwrap_or_else(|e| {
        eprintln!("pitterpat: could not ask \"{}\": {e}", question.text);
        None
    })
}

pub fn tell(text: &str) {
    let told = zruntime::block_on(async {
        let bus = zbus::Connection::session().await?;
        show(&bus, text, Vec::new()).await
    });
    if let Err(e) = told {
        eprintln!("pitterpat: could not show a message: {e}");
    }
}

async fn show(bus: &zbus::Connection, text: &str, actions: Vec<&str>) -> zbus::Result<u32> {
    let stays = if actions.is_empty() { -1i32 } else { 0 };
    let hints = HashMap::from([("desktop-entry", Variant::from("io.github.rephlexzero.pitterpat"))]);
    let note =
        ("Pitterpat", 0u32, "io.github.rephlexzero.pitterpat", "Pitterpat", text, actions, hints, stays);
    bus.call_method(Some(SERVICE), PATH, Some(SERVICE), "Notify", &note).await?.body().deserialize()
}

async fn notify(q: &Question) -> zbus::Result<Option<bool>> {
    let bus = zbus::Connection::session().await?;
    let service = Some(SERVICE);
    let can: Vec<String> =
        bus.call_method(service, PATH, service, "GetCapabilities", &()).await?.body().deserialize()?;
    let buttons = can.iter().any(|c| c == "actions");
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .interface(SERVICE)
        .path(PATH)
        .build()?;
    let mut answers = zbus::MessageStream::for_match_rule(rule, &bus, None).await?;
    let actions = if buttons { vec!["yes", q.yes, "no", q.no] } else { Vec::new() };
    let text = if buttons { &q.text } else { &q.hint };
    let id = show(&bus, text, actions).await?;
    if !buttons {
        return Ok(None);
    }
    while let Some(message) = answers.next().await {
        let message = message?;
        let member = message.header().member().map(|m| m.to_string()).unwrap_or_default();
        match member.as_str() {
            "ActionInvoked" => {
                let (from, key): (u32, String) = message.body().deserialize()?;
                if from == id && key != "default" {
                    return Ok(Some(key == "yes"));
                }
            }
            "NotificationClosed" => {
                let (from, _): (u32, u32) = message.body().deserialize()?;
                if from == id {
                    return Ok(None);
                }
            }
            _ => {}
        }
    }
    Ok(None)
}
