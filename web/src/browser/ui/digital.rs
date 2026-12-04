use super::*;
pub(super) fn select(state: &Rc<RefCell<Ui>>, enabled: bool) {
    let mut ui = state.borrow_mut();
    let changed = ui.digital != enabled;
    ui.digital = enabled;
    ui.sequence_mode = false;
    set_front_plate(deck_position(ui.active));
    drop(ui);
    input("side-binary").set_checked(enabled);
    let _ = el("device-view")
        .class_list()
        .toggle_with_force("digital-mode", enabled);
    if changed {
        send(state, "audio-mode");
        disabled("export", true);
        let _ = el("export").remove_attribute("href");
    }
    send(state, "sequence-mode");
    show_workspace(state);
}
pub(super) fn status(state: &Rc<RefCell<Ui>>, data: &JsValue) {
    let name = string(data, "state");
    let seconds = number(data, "seconds");
    let position = number(data, "position");
    text(
        "digital-length",
        &if name == "Recording" {
            format!("{position:.2}s / 60s")
        } else if seconds > 0. {
            format!("{seconds:.2}s")
        } else {
            "EMPTY".into()
        },
    );
    let _ = el("digital-length").set_attribute("data-seconds", &seconds.to_string());
    let _ =
        el("digital-length").set_attribute("data-revision", &number(data, "revision").to_string());
    let _ = el("transport-state").set_attribute("data-digital", "true");
    let _ = el("digital-progress-bar")
        .unchecked_into::<HtmlElement>()
        .style()
        .set_property(
            "width",
            &format!(
                "{}%",
                (position
                    / if name == "Recording" {
                        60.
                    } else {
                        seconds.max(0.000016)
                    }
                    * 100.)
                    .clamp(0., 100.)
            ),
        );
    disabled(
        "digital-clear",
        !state.borrow().ready || !matches!(name.as_str(), "Stopped" | "Empty") || seconds == 0.,
    );
    let recording = matches!(name.as_str(), "Recording" | "Overdubbing");
    let _ = el("record-led")
        .class_list()
        .toggle_with_force("on", recording);
    let _ = el("play-led")
        .class_list()
        .toggle_with_force("on", matches!(name.as_str(), "Playing" | "Overdubbing"));
    text(
        "device-note",
        match name.as_str() {
            "Recording" => "Set loop starts playback. Stop keeps the take.",
            "Overdubbing" => "Adding to the loop. REC finishes this layer.",
            "Playing" => "Overdub adds a layer.",
            "Empty" => "Choose an input, then press Record.",
            _ => "PLAY resumes. REC starts a new recording.",
        },
    );
}
pub(super) fn init(state: &Rc<RefCell<Ui>>) {
    for (id, enabled) in [("digital-mode", true), ("tape-mode", false)] {
        let s = state.clone();
        bind(el(id).as_ref(), "click", move |_| select(&s, enabled));
    }
    let s = state.clone();
    bind(el("side-binary").as_ref(), "change", move |_| {
        select(&s, input("side-binary").checked())
    });
    let s = state.clone();
    bind(el("digital-clear").as_ref(), "click", move |_| {
        send(&s, "digital-clear")
    });
}
