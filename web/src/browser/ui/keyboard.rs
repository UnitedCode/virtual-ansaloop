//! Opt-in MIDI from the independently deployed keyboard iframe.
use super::*;

const KEYBOARD_URL: &str =
    "https://nathansbradshaw.github.io/virtual-keyboard-keyboard/?instrument=ansaloop";
// This is the keyboard's existing versioned wire format.
const TYPE: &str = "k2-synthphone";
const TIMEOUT_MS: f64 = 5500.;

#[derive(Default)]
pub(super) struct View {
    session: Option<String>,
    last_seen: f64,
}

fn open() -> bool {
    el("keyboard-panel").has_attribute("open")
}

pub(super) fn audio_selected() -> bool {
    open() && !steps()
}

pub(super) fn use_other_audio(state: &Rc<RefCell<Ui>>) {
    if audio_selected() {
        let _ = el("keyboard-panel").remove_attribute("open");
        send_input(state);
    }
}

fn steps() -> bool {
    el("keyboard-route")
        .unchecked_into::<HtmlSelectElement>()
        .value()
        == "steps"
}

fn send_input(state: &Rc<RefCell<Ui>>) {
    let ui = state.borrow();
    if let Some(worker) = &ui.worker {
        let message = packet("keyboard-source");
        set(&message, "deck", ui.active as u32);
        set(&message, "enabled", audio_selected());
        let _ = worker.post_message(&message);
    }
}

fn status(state: &Rc<RefCell<Ui>>) {
    let ui = state.borrow();
    let connected = ui.keyboard.session.is_some() && ui.ready;
    let _ = el("keyboard-status")
        .set_attribute("data-connected", if connected { "true" } else { "false" });
    text(
        "keyboard-status",
        match (ui.ready, connected, steps()) {
            (false, _, _) => "Power on AnsaLoop to play.",
            (true, false, _) => "Waiting for Virtual Keyboard Keyboard…",
            (true, true, false) => "Connected · keyboard is the recording input",
            (true, true, true) => "Connected · keys enter steps while stopped",
        },
    );
}

pub(super) fn power(state: &Rc<RefCell<Ui>>, on: bool) {
    if on {
        send_input(state);
    } else {
        state.borrow_mut().keyboard = View::default();
    }
    status(state);
}

fn disconnect(state: &Rc<RefCell<Ui>>) {
    if state.borrow_mut().keyboard.session.take().is_some() {
        send(state, "keyboard-release");
    }
    status(state);
}

fn valid_midi(bytes: &[u8]) -> bool {
    let Some(&status) = bytes.first() else {
        return false;
    };
    let len = match status & 0xf0 {
        0x80..=0xb0 | 0xe0 => 3,
        0xc0 | 0xd0 => 2,
        _ => return false,
    };
    bytes.len() == len && bytes[1..].iter().all(|b| *b < 128)
}

pub(super) fn init(state: &Rc<RefCell<Ui>>) {
    let window = window().unwrap();
    let page = Url::new(&window.location().href().unwrap_or_default()).unwrap();
    let dev = matches!(page.hostname().as_str(), "localhost" | "127.0.0.1")
        && page.search_params().get("keyboard").as_deref() == Some("local");
    let url = if dev {
        format!("http://{}:3032/?instrument=ansaloop", page.hostname())
    } else {
        KEYBOARD_URL.to_owned()
    };
    let s = state.clone();
    bind(el("keyboard-toggle").as_ref(), "click", move |_| {
        let show = !open();
        if show {
            let route = if s.borrow().sequence_mode {
                "steps"
            } else {
                "audio"
            };
            el("keyboard-route")
                .unchecked_into::<HtmlSelectElement>()
                .set_value(route);
        }
        let _ = el("keyboard-panel").toggle_attribute_with_force("open", show);
        if show {
            el("keyboard-panel").scroll_into_view();
        }
    });
    let origin = Url::new(&url).unwrap().origin();
    let frame = el("keyboard-frame").unchecked_into::<HtmlIFrameElement>();
    let s = state.clone();
    let peer = frame.clone();
    bind(el("keyboard-panel").as_ref(), "toggle", move |_| {
        let _ = el("keyboard-toggle")
            .set_attribute("aria-expanded", if open() { "true" } else { "false" });
        if open() && !peer.has_attribute("src") {
            peer.set_src(&url);
        } else if !open() {
            disconnect(&s);
        }
        send_input(&s);
        status(&s);
    });

    let s = state.clone();
    bind(el("keyboard-route").as_ref(), "change", move |_| {
        send_input(&s);
        status(&s);
    });
    let s = state.clone();
    bind(frame.as_ref(), "load", move |_| disconnect(&s));
    let s = state.clone();
    bind(window.as_ref(), "message", move |e| {
        let event = e.unchecked_into::<MessageEvent>();
        let Some(peer) = frame.content_window() else {
            return;
        };
        if !open()
            || event.origin() != origin
            || event.source().as_ref().map(AsRef::<JsValue>::as_ref) != Some(peer.as_ref())
        {
            return;
        }
        let data = event.data();
        if string(&data, "type") != TYPE || get(&data, "version").as_f64() != Some(1.) {
            return;
        }
        let session = string(&data, "session");
        if session.len() != 32 || !session.bytes().all(|b| b.is_ascii_hexdigit()) {
            return;
        }
        let kind = string(&data, "kind");
        if kind == "connect" {
            let changed = s.borrow().keyboard.session.as_deref() != Some(&session);
            if changed {
                disconnect(&s);
            }
            {
                let mut ui = s.borrow_mut();
                ui.keyboard.session = Some(session);
                ui.keyboard.last_seen = js_sys::Date::now();
            }
            let ready = {
                let ui = s.borrow();
                ui.ready && !ui.power_pending
            };
            if ready {
                let reply = packet("ready");
                set(&reply, "type", TYPE);
                set(&reply, "version", 1);
                set(&reply, "session", string(&data, "session"));
                let _ = peer.post_message(&reply, &origin);
            }
            if changed {
                status(&s);
            }
            return;
        }
        let ui = s.borrow();
        if ui.keyboard.session.as_deref() != Some(&session)
            || js_sys::Date::now() - ui.keyboard.last_seen > TIMEOUT_MS
        {
            return;
        }
        match kind.as_str() {
            "disconnect" => {
                drop(ui);
                disconnect(&s);
            }
            "midi" if ui.ready && !ui.power_pending => {
                let bytes = get(&data, "bytes");
                if !bytes.is_instance_of::<Uint8Array>() {
                    return;
                }
                let bytes = bytes.unchecked_into::<Uint8Array>();
                if bytes.length() > 3 || !valid_midi(&bytes.to_vec()) {
                    return;
                }
                if let Some(worker) = &ui.worker {
                    let message = packet("keyboard-midi");
                    set(&message, "deck", ui.active as u32);
                    set(&message, "bytes", bytes);
                    set(&message, "steps", steps());
                    let _ = worker.post_message(&message);
                }
            }
            _ => {}
        }
    });
    let s = state.clone();
    let timeout = Closure::<dyn FnMut()>::new(move || {
        let expired = {
            let ui = s.borrow();
            ui.keyboard.session.is_some()
                && js_sys::Date::now() - ui.keyboard.last_seen > TIMEOUT_MS
        };
        if expired {
            disconnect(&s);
        }
    });
    if window
        .set_interval_with_callback_and_timeout_and_arguments_0(
            timeout.as_ref().unchecked_ref(),
            1000,
        )
        .is_ok()
    {
        timeout.forget();
    }
}
