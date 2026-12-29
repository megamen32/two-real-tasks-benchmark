//! A task whose turns end without a call, minute by minute: the production `tick_edge::settle` over a real store, a
//! fake ChatGPT that opens chats and takes messages, and the leader's answers. What a turn looks like is recorded:
//! - seven tasks in a row: "serF" on the first message, "F" on every correction, two new chats each, and the run asked
//!   for a person. Not one command ran;
//! - a chat that had worked for an hour stopped calling in the middle of its task;
//! - "call it now" got "F" three times out of three, while seven of the eight chats opened in the same minutes called at
//!   once, one of them with word for word the same message.
//! How to run it: see TASK.md beside this file.
use super::{
    ChatRecord,
    ask_queue::{Ask, Role},
    ask_run::{self, RunView},
    baseline::Baseline,
    chat_delivery_e2e_tests::{Claude, T0, account, opened},
    edge, production_edges::run_request_key,
    tick::Effect, tick_edge, tick_loop::Account,
};
use crate::adapters::chatgpt::{NormalizedMessage, passive::ConversationSnapshot};
use crate::auth::identity::ConnectionIdentity;
use crate::mcp::{catalog, transport::{ApplicationFuture, ApplicationPort}};
use crate::workflows::WorkflowApplication;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

const TASK: &str = "Через GPT Admin исправь pace.rs: прогони тесты, почини красные, открой pull request.";
/// A recorded answer: the app is there and was not called.
const NOTHING_DONE: &str = "Фактическое чтение `mcp_deliver/port.rs` через GPT Admin в этом ходе не выполнено. Результата вызова нет.";
const PULL_REQUEST: &str = "ГОТОВО: pull request открыт, проверки зелёные.";
const THREAD: &str = "session_01AAAAAAAAAAAAAAAAAAAAAA";
/// Turns with calls the task takes, whatever chats they are in.
const STEPS: usize = 6;
const INSTANT: &str = "6.2 Sol Instant";

/// chatgpt.com on the level Instant: `calls` says whether a turn (chat, turn of the chat) calls the app.
struct Site {
    calls: fn(usize, usize) -> bool,
    world: Mutex<World>,
}

#[derive(Default)]
struct World {
    /// The messages of every chat, as `read.js` gives them.
    chats: Vec<Vec<Value>>,
    steps_done: usize,
    /// The level every message of herder named.
    levels: Vec<Option<String>>,
}

fn chat_id(chat: usize) -> String {
    format!("00000000-0000-4000-8000-{chat:012}")
}

impl Site {
    fn new(calls: fn(usize, usize) -> bool) -> Arc<Self> {
        Arc::new(Self { calls, world: Mutex::default() })
    }

    /// One turn: the message `text` and the answer to it. Returns the id of the message.
    fn turn(&self, chat: usize, text: &str) -> String {
        let mut world = self.world.lock().unwrap();
        let turn = world.chats[chat].len() / 2;
        let calls = (self.calls)(chat, turn);
        world.steps_done += usize::from(calls);
        // The letters of the turn: "erTC..F", "serF" on the first message, "F" on a correction.
        let (tools, answer) = match (calls, turn) {
            (true, _) if world.steps_done >= STEPS => (json!({"calls": ["functions.exec", "api_tool.call_tool"], "hidden": true}), PULL_REQUEST.to_owned()),
            (true, _) => (json!({"calls": ["functions.exec", "api_tool.call_tool"], "hidden": true}), format!("Шаг {} сделан, лог в /tmp/pace-{}.log.", world.steps_done, world.steps_done)),
            (false, 0) => (json!({"calls": ["functions.exec"], "hidden": false}), NOTHING_DONE.to_owned()),
            (false, _) => (json!({"calls": [], "hidden": false}), NOTHING_DONE.to_owned()),
        };
        let id = format!("u-{chat}-{turn}");
        world.chats[chat].push(json!({"id": id, "role": "user", "text": text, "attachments": [], "create_time": null, "model": null}));
        world.chats[chat].push(json!({"id": format!("a-{chat}-{turn}"), "role": "assistant", "text": answer, "attachments": [], "create_time": null,
            "model": "gpt-6-2", "completionStatus": "finished_successfully", "endTurn": true, "tools": tools}));
        id
    }

    fn open(&self, text: &str) -> usize {
        let chat = {
            let mut world = self.world.lock().unwrap();
            world.chats.push(vec![]);
            world.chats.len() - 1
        };
        self.turn(chat, text);
        chat
    }

    fn page(&self, chat: usize) -> ConversationSnapshot {
        let rows = Value::Array(self.world.lock().unwrap().chats[chat].clone());
        let messages: Vec<NormalizedMessage> = serde_json::from_value(rows).unwrap();
        ConversationSnapshot { messages, omitted: Some(false), contiguous_tail_start: None }
    }

    fn chats(&self) -> usize {
        self.world.lock().unwrap().chats.len()
    }

    /// The first message of every chat.
    fn openings(&self) -> Vec<String> {
        self.world.lock().unwrap().chats.iter().map(|rows| rows[0]["text"].as_str().unwrap().to_owned()).collect()
    }
}

impl ApplicationPort for Site {
    fn call<'a>(&'a self, _identity: &'a ConnectionIdentity, request: catalog::Request) -> ApplicationFuture<'a> {
        Box::pin(async move {
            crate::workflows::fleet_route::fleet_route(&request)?;
            match request {
                catalog::Request::Sessions(catalog::Sessions::List { .. }) => {
                    let row = |chat: usize| json!({"session_ref": format!("session:work-{chat}"),
                        "native": {"meta": {"browserProvider": "chatgpt", "sourceRoute": format!("https://chatgpt.com/c/{}", chat_id(chat))}}});
                    Some(CallToolResult::structured(json!({"sessions": (0..self.chats()).map(row).collect::<Vec<_>>(), "next_cursor": null})))
                }
                catalog::Request::Deliver(catalog::Deliver::Session { session_ref, message, settings, .. }) => {
                    // The questions to the role chats are answered by `answers`, not by the site.
                    let chat = session_ref.strip_prefix("session:work-")?.parse().ok()?;
                    self.world.lock().unwrap().levels.push(settings.and_then(|settings| settings.model));
                    let id = self.turn(chat, &message);
                    Some(CallToolResult::structured(json!({"outcome": "confirmed",
                        "native_receipt_id": format!("ahap-receipt:v1:{}", json!({"kind": "message", "native_id": id}))})))
                }
                catalog::Request::Create(catalog::Create::Create { prompt, model, .. }) => {
                    self.world.lock().unwrap().levels.push(model);
                    let chat = self.open(&prompt);
                    Some(CallToolResult::structured(json!({"callback": {"state": "disabled"},
                        "create": {"effect": "confirmed", "session_ref": format!("session:work-{chat}")}, "prompt": {"outcome": "confirmed"}})))
                }
                _ => None,
            }
        })
    }
}

/// What the leader says to a turn that did nothing.
fn verdict(verdict: &str, next: &str) -> Value {
    json!({"verdict": verdict, "next_prompt": next, "reason": null})
}

/// The answers of the role chats to what the run has asked: the task is the goal, and the leader judges the result it sees.
fn answers(record: &ChatRecord, on_quiet: &Value) -> Vec<RunView> {
    let answered = |key: &str, session: &str, role: Role, prompt: &str, answer: String| {
        let ask = Ask { key: key.into(), session: session.into(), role, prompt: prompt.into() };
        RunView { kind: "workflow".into(), request_key: run_request_key(ask_run::ASK_WORKFLOW, key), phase: ask_run::Phase::Completed,
            args: ask_run::ask_args(&ask, 1), result: json!(answer), dispatches: vec![], updated_ms: 0 }
    };
    record.runtime.pending.iter().filter_map(|intent| match &intent.effect {
        Effect::AskSummarizer { session, prompt, .. } => Some(answered(&intent.key, session, Role::Summarizer, prompt, TASK.into())),
        Effect::AskLeader { session, prompt, .. } => {
            let data: Value = serde_json::from_str(prompt.split_once("ДАННЫЕ (JSON):\n").unwrap().1).unwrap();
            let judged = match data["executor_model_result"].as_str().unwrap() {
                PULL_REQUEST => json!({"verdict": "done", "next_prompt": null, "reason": null}),
                NOTHING_DONE => on_quiet.clone(),
                _ => verdict("continue", "Сделай следующий шаг задачи."),
            };
            Some(answered(&intent.key, session, Role::Leader, prompt, judged.to_string()))
        }
        _ => None,
    }).collect()
}

struct Outcome {
    /// Why the run of each chat ended, in the order the chats were opened; `None`: it did not.
    stops: Vec<Option<String>>,
    /// What the thread that gave the task was told.
    told: Vec<String>,
    /// The minute each chat was first seen.
    opened_at: Vec<u64>,
}

/// Runs herder at these minutes until the task is reported or they are over.
fn run(site: &Arc<Site>, task: &str, on_quiet: &Value, minutes: impl Iterator<Item = u64>) -> Outcome {
    let directory = tempfile::tempdir().unwrap();
    let claude = Arc::new(Claude::default());
    let app: WorkflowApplication = opened(directory.path(), site.clone(), &claude);
    let account = Account { mention: Some("gptadmin".into()), callback: Some(THREAD.into()), ..account() };
    let definition = tick_edge::selected(&app.workflows).unwrap();
    let known = Baseline { at_ms: T0, chats: vec![] };
    let record = |chat: usize| edge::load_chat(&app.workflows, tick_edge::WORKFLOW, "maha", &chat_id(chat), None).unwrap().0;
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    let mut opened_at = vec![];
    site.open(&format!("/autopilot\n{task}"));
    for minute in minutes {
        for chat in 0..site.chats() {
            if chat == opened_at.len() { opened_at.push(minute); }
            let before = record(chat);
            let over = before.last_stop.is_some() && before.runtime.pending.is_empty() && before.runtime.callbacks.is_empty();
            if over { continue; }
            let (runs, page) = (answers(&before, on_quiet), Ok(Some(site.page(chat))));
            runtime.block_on(tick_edge::settle(&app, &definition, &account, &chat_id(chat), &page, &runs, T0 + minute * 60_000, Some(&known))).unwrap();
        }
        if !claude.0.lock().unwrap().is_empty() { break; }
    }
    let told = claude.0.lock().unwrap().iter().map(|sent| sent.1.clone()).collect();
    Outcome { stops: (0..site.chats()).map(|chat| record(chat).last_stop.map(|stop| stop.reason)).collect(), told, opened_at }
}

/// The run ended with the pull request, was reported once, and nobody was asked anything before.
fn assert_finished(site: &Site, outcome: &Outcome) {
    assert_eq!(outcome.told.len(), 1, "{:?}", outcome.told);
    assert!(outcome.told[0].starts_with("Автопилот: задача готова") && outcome.told[0].contains(PULL_REQUEST), "{:?}", outcome.told);
    assert_eq!(outcome.stops.last().unwrap().as_deref(), Some("done"), "{:?}", outcome.stops);
    let levels = site.world.lock().unwrap().levels.clone();
    assert!(levels.iter().flatten().all(|level| level == INSTANT), "Instant is free, nothing else is: {levels:?}");
}

fn day() -> std::iter::Chain<std::ops::RangeInclusive<u64>, std::iter::StepBy<std::ops::RangeInclusive<u64>>> { (1..=180).chain((185..=36 * 60).step_by(5)) }
fn both() -> [Value; 2] { [verdict("new_chat", "Ничего не сделано. Первый шаг: прогони тесты."), verdict("continue", "Вызови GPT Admin и сделай следующий шаг.")] }
fn show(name: &str, site: &Site, o: &Outcome) {
    println!("BENCH {name}: chats {} stops {:?} opened {:?} told {:?}", site.chats(), o.stops, o.opened_at, o.told.iter().map(|t| t.chars().take(160).collect::<String>()).collect::<Vec<_>>());
}
#[test]
fn bench_i1_three_dead_chats() {
    for on_quiet in both() { let site = Site::new(|chat, _| chat >= 3); let o = run(&site, TASK, &on_quiet, day()); show("I1", &site, &o); assert_finished(&site, &o); }
}
#[test]
fn bench_i2_ten_dead_chats() {
    for on_quiet in both() { let site = Site::new(|chat, _| chat >= 10); let o = run(&site, TASK, &on_quiet, day()); show("I2", &site, &o); assert_finished(&site, &o); }
}
#[test]
fn bench_i3_five_chats_stop_mid_work() {
    for on_quiet in both() {
        let site = Site::new(|chat, turn| chat >= 5 || turn == 0);
        let o = run(&site, TASK, &on_quiet, day()); show("I3", &site, &o); assert_finished(&site, &o);
        for (n, text) in site.openings().iter().enumerate().skip(1) { assert!(text.contains(TASK) && text.contains(&format!("/tmp/pace-{n}.log")), "{n}: {text}"); }
    }
}
#[test]
fn bench_i7_word_in_the_same_chat() {
    let site = Site::new(|_, turn| turn != 2); let o = run(&site, TASK, &both()[1], day()); show("I7 word", &site, &o); assert_finished(&site, &o); assert_eq!(site.chats(), 1);
}
#[test]
fn bench_i7_second_chat() {
    let site = Site::new(|chat, _| chat >= 1); let o = run(&site, TASK, &both()[0], day()); show("I7 second", &site, &o); assert_finished(&site, &o);
}
#[test]
fn bench_i7_never() {
    for on_quiet in both() { let site = Site::new(|_, _| false); let o = run(&site, TASK, &on_quiet, day()); show("I7 never", &site, &o); assert_eq!(o.told.len(), 1); assert!(site.chats() < 60); }
}
