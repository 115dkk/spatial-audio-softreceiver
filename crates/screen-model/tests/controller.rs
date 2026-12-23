#![forbid(unsafe_code)]

use screen_fixtures::snapshot;
use screen_model::{Begin, Controller, SkinQuestion, Tab};
use ssr_types::app::{Intent, Language, NextAction, Phase, Skin, UserError};
use ssr_types::status::EngineStatus;

fn at(name: &str) -> Controller {
    Controller::new(snapshot(name, Language::Ko).unwrap(), Tab::Status)
}

fn refusal(next: NextAction) -> UserError {
    UserError {
        message: "거절".to_owned(),
        next,
    }
}

fn sent(controller: &mut Controller, intent: Intent) -> u64 {
    match controller.begin(intent) {
        Begin::Send(serial) => serial,
        other => panic!("not sent: {other:?}"),
    }
}

#[test]
fn one_intent_at_a_time_until_the_snapshot_after_the_reply() {
    let mut controller = at("ready");
    let serial = sent(&mut controller, Intent::Enable);
    assert!(controller.moment().is_sending(|it| *it == Intent::Enable));
    assert_eq!(controller.begin(Intent::Disable), Begin::Busy);

    // A snapshot that was on its way before the reply does not unlock.
    controller.show(snapshot("ready", Language::Ko).unwrap());
    assert!(controller.moment().busy());
    controller.replied(serial, Ok(()));
    assert!(controller.moment().busy());
    controller.show(snapshot("running", Language::Ko).unwrap());
    assert!(!controller.moment().busy());
}

#[test]
fn a_reply_without_a_snapshot_settles_and_a_late_one_changes_nothing() {
    let mut controller = at("ready");
    let first = sent(&mut controller, Intent::Enable);
    controller.replied(first, Ok(()));
    controller.settle(first);
    assert!(!controller.moment().busy());
    let second = sent(&mut controller, Intent::Enable);
    controller.settle(first);
    controller.replied(first, Err(refusal(NextAction::None)));
    assert!(controller.moment().busy());
    assert!(controller.moment().errors.is_empty());
    controller.settle(second);
    assert!(!controller.moment().busy());
}

#[test]
fn a_refusal_stays_until_the_state_moves_on() {
    let mut controller = at("running");
    let serial = sent(&mut controller, Intent::Recheck);
    controller.replied(serial, Err(refusal(NextAction::None)));
    let bands = controller.moment().errors;
    assert_eq!(bands.len(), 1);
    assert!(!bands[0].kept);

    // Another minute of health and new meter numbers are not a new state.
    let mut same = snapshot("running", Language::Ko).unwrap();
    same.health.minutes.pop();
    if let Some(engine) = same.engine.as_mut() {
        engine.output_restarts += 1;
    }
    controller.show(same);
    assert_eq!(controller.moment().errors.len(), 1);

    controller.show(snapshot("ready", Language::Ko).unwrap());
    assert!(controller.moment().errors.iter().all(|band| band.kept));
}

#[test]
fn a_closed_error_comes_back_when_its_sentence_changes() {
    let mut with_error = snapshot("ready", Language::Ko).unwrap();
    with_error.error = Some(refusal(NextAction::None));
    let mut controller = Controller::new(with_error.clone(), Tab::Status);
    assert!(controller.moment().errors[0].kept);
    controller.dismiss(&refusal(NextAction::None));
    assert!(controller.moment().errors.is_empty());
    controller.show(with_error.clone());
    assert!(controller.moment().errors.is_empty());

    with_error.error.as_mut().unwrap().message = "다른 문장".to_owned();
    controller.show(with_error);
    assert_eq!(controller.moment().errors.len(), 1);
}

#[test]
fn an_error_with_something_to_do_cannot_be_closed() {
    let mut with_error = snapshot("ready", Language::Ko).unwrap();
    with_error.error = Some(refusal(NextAction::Retry));
    let mut controller = Controller::new(with_error, Tab::Status);
    controller.dismiss(&refusal(NextAction::Retry));
    assert_eq!(controller.moment().errors.len(), 1);
}

#[test]
fn meters_count_only_while_running() {
    let status = |restarts| EngineStatus {
        output_restarts: restarts,
        ..EngineStatus::default()
    };
    let mut controller = at("ready");
    assert!(!controller.meter(status(7)));
    let mut controller = at("running");
    assert!(controller.meter(status(7)));
    assert_eq!(controller.moment().engine.unwrap().output_restarts, 7);
    controller.show(snapshot("running", Language::Ko).unwrap());
    assert_ne!(controller.moment().engine.unwrap().output_restarts, 7);
}

#[test]
fn the_output_list_is_open_only_while_ready() {
    let mut controller = at("ready");
    controller.change_view(|view| view.tab = Tab::Settings);
    controller.choose_output();
    assert_eq!(controller.view().tab, Tab::Status);
    assert!(controller.view().outputs_open);
    controller.show(snapshot("running", Language::Ko).unwrap());
    assert!(!controller.view().outputs_open);
}

#[test]
fn the_playground_asks_on_the_way_in_and_twice_on_the_way_out() {
    let mut controller = at("ready");
    assert_eq!(
        controller.begin(Intent::SetSkin(Skin::Playground)),
        Begin::Asked
    );
    assert_eq!(controller.view().skin_question, Some(SkinQuestion::Enter));
    controller.decline();
    assert!(!controller.moment().busy());

    controller.begin(Intent::SetSkin(Skin::Playground));
    let (serial, intent) = controller.agree().unwrap();
    assert_eq!(*intent, Intent::SetSkin(Skin::Playground));
    controller.replied(serial, Ok(()));
    let mut playground = snapshot("ready", Language::Ko).unwrap();
    playground.skin = Skin::Playground;
    controller.show(playground);
    assert_eq!(controller.skin(), Skin::Playground);

    let to = Skin::Pedal;
    assert_eq!(controller.begin(Intent::SetSkin(to)), Begin::Asked);
    assert_eq!(
        controller.view().skin_question,
        Some(SkinQuestion::Leave { to })
    );
    assert!(controller.agree().is_none());
    assert_eq!(
        controller.view().skin_question,
        Some(SkinQuestion::LeaveAgain { to })
    );
    assert_eq!(*controller.agree().unwrap().1, Intent::SetSkin(to));
}

#[test]
fn the_closing_screen_keeps_its_skin() {
    let mut pedal = snapshot("ready", Language::Ko).unwrap();
    pedal.skin = Skin::Pedal;
    let mut controller = Controller::new(pedal, Tab::Status);
    let quit = snapshot("quit", Language::Ko).unwrap();
    assert_eq!(quit.phase, Phase::Quit);
    controller.show(quit);
    assert_eq!(controller.skin(), Skin::Pedal);
}
