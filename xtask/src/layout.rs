//! Sequencer panel envelope study in millimeters.
use std::{fmt::Write, fs, path::Path};

const WIDTH: f64 = 176.;
const DEPTH: f64 = 36.;
#[cfg(test)]
const EDGE: f64 = 3.;
const FIRST: f64 = 11.;
const PITCH: f64 = 10.;
const LED_Y: f64 = 8.;
const KEY_Y: f64 = 22.;
const MOUNTS: [(f64, f64); 3] = [(7., 30.), (88., 30.), (169., 30.)];
// Reserve both the package and its lands. Coordinates are on the enclosure face.
const REVERSE: [(&str, f64, f64, f64, f64); 5] = [
    ("TLC59282", 84., 13.9, 10., 7.5),
    ("74HC165", 43., 13.9, 6.5, 7.5),
    ("74HC165", 126., 13.9, 6.5, 7.5),
    ("8-pin JST SH", 169., 14., 5.2, 11.),
    ("16 pull-ups", 108., 28.5, 19., 6.),
];

fn svg(width: f64, height: f64, body: &str) -> String {
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}mm" height="{height}mm" viewBox="0 0 {width} {height}"><style>text{{font-family:ui-monospace,monospace}} .line{{stroke:#64738a;stroke-width:.25;fill:none}}</style>{body}</svg>"##
    )
}

fn face() -> String {
    let mut s = String::from(
        r##"<defs><linearGradient id="case" x1="0" y1="0" x2="0" y2="1" gradientUnits="objectBoundingBox"><stop stop-color="#b5a98e"/><stop offset=".15" stop-color="#d8ccb2"/><stop offset=".86" stop-color="#a09174"/><stop offset="1" stop-color="#73654e"/></linearGradient><linearGradient id="tray" x2="0" y2="1"><stop stop-color="#575043"/><stop offset="1" stop-color="#80745d"/></linearGradient></defs>
<rect x=".35" y=".35" width="175.3" height="35.3" rx="1.8" fill="url(#case)" stroke="#4e4739" stroke-width=".7"/>
<rect x="2" y="16" width="172" height="12" rx=".9" fill="url(#tray)" stroke="#685b48" stroke-width=".35"/>
<path d="M2 4.2h172 M2 32.8h172 M2 33.6h172" stroke="#5d5140" stroke-width=".24"/>
<text x="88" y="3.65" text-anchor="middle" fill="#463b2d" font-size="2.4" letter-spacing=".85">STEP SEQUENCER</text>"##,
    );
    for (x, y) in MOUNTS {
        write!(s, r##"<circle cx="{x}" cy="{y}" r="1.15" fill="#857865" stroke="#51483a" stroke-width=".3"/><path d="M{} {y}h1.5" stroke="#41382c" stroke-width=".3"/>"##, x - 0.75).unwrap();
    }
    for step in 0..16 {
        let x = FIRST + f64::from(step) * PITCH;
        write!(s, r##"<circle cx="{x}" cy="{LED_Y}" r="1.95" fill="#382d23" stroke="#e1d4b8" stroke-width=".3"/><circle cx="{x}" cy="{LED_Y}" r="1.45" fill="#4e211d"/><text x="{x}" y="13.85" text-anchor="middle" font-weight="600" font-size="2.65" fill="#40352b">{:02}</text>"##, step + 1).unwrap();
    }
    for x in [46., 86., 126.] {
        write!(
            s,
            r##"<path d="M{x} 6v8.5" stroke="#796a54" stroke-width=".35"/>"##
        )
        .unwrap();
    }
    s
}

fn board(reverse: bool) -> String {
    let mut s = String::from(
        r##"<rect x="3" y="3" width="170" height="30" rx=".9" fill="#294b3c" stroke="#829882" stroke-width=".35"/>"##,
    );
    for (x, y) in MOUNTS {
        write!(s,r##"<circle cx="{x}" cy="{y}" r="2.5" fill="none" stroke="#d1b16c" stroke-width=".25"/><circle cx="{x}" cy="{y}" r="1.35" fill="#132e23"/>"##).unwrap();
    }
    for step in 0..16 {
        let x = FIRST + f64::from(step) * PITCH;
        let fill = if reverse { "none" } else { "#30312b" };
        write!(s,r##"<rect x="{}" y="{}" width="6.2" height="6.2" rx=".3" fill="{fill}" stroke="#a3b29b" stroke-width=".2"/><circle cx="{x}" cy="{LED_Y}" r="1.73" fill="none" stroke="#beaf85" stroke-width=".2"/>"##, x - 3.1, KEY_Y - 3.1).unwrap();
        for y in [LED_Y - 1.27, LED_Y + 1.27] {
            pad(&mut s, x, y, 0.45);
        }
        for dx in [-3.25, 3.25] {
            for dy in [-2.25, 2.25] {
                pad(&mut s, x + dx, KEY_Y + dy, 0.5);
            }
        }
        if !reverse {
            write!(s,r##"<circle cx="{x}" cy="{KEY_Y}" r="1.75" fill="#b98a44"/><text x="{x}" y="29.5" text-anchor="middle" fill="#eee1bf" font-size="2.1">{}</text>"##, step+1).unwrap();
        }
    }
    if reverse {
        for (name, x, y, w, h) in REVERSE {
            write!(s,r##"<rect x="{}" y="{}" width="{w}" height="{h}" rx=".25" fill="#263430" stroke="#e4c78f" stroke-width=".25" stroke-dasharray=".65 .4"/><text x="{x}" y="{}" text-anchor="middle" fill="#f4e4c3" font-size="1.45">{name}</text>"##, x-w/2., y-h/2., y+0.5).unwrap();
        }
    }
    s
}

fn pad(s: &mut String, x: f64, y: f64, hole: f64) {
    write!(s,r##"<circle cx="{x}" cy="{y}" r=".85" fill="#c6b57e"/><circle cx="{x}" cy="{y}" r="{hole}" fill="#132e23"/>"##).unwrap();
}

fn drawing() -> String {
    let mut s = String::from(
        r##"<rect width="204" height="165" fill="#f1ede1"/><g fill="#354435"><text x="14" y="10" font-size="4.7">AnsaLoop step panel</text><text x="14" y="16" font-size="2.8">Envelope study · all dimensions in mm</text></g>
<path class="line" d="M14 26v-5m176 5v-5M14 22h176M192 27h5m-5 36h5m-2-36v36"/>
<text x="102" y="21" text-anchor="middle" font-size="3" fill="#435271">176</text>
<text x="200" y="45" text-anchor="middle" font-size="3" fill="#435271" transform="rotate(90 200 45)">36</text><g transform="translate(14 27)">"##,
    );
    s.push_str(&face());
    for step in 0..16 {
        let x = FIRST + f64::from(step) * PITCH;
        write!(s,r##"<rect x="{}" y="17.5" width="8" height="9" rx=".7" fill="#ddd0b6" stroke="#8c7c61" stroke-width=".35"/>"##, x-4.).unwrap();
    }
    s.push_str(r##"</g><text x="14" y="71" font-size="2.8" fill="#354435">10 pitch · 8 × 9 guided caps · Ø3.3 openings · 16 tactile switches</text>
<text x="14" y="78" font-size="2.8" fill="#354435">170 × 30 × 1.6 PCB · reverse components shown through the board</text><g transform="translate(14 81)">"##);
    s.push_str(&board(true));
    s.push_str(r##"</g><g transform="translate(14 123)">
<path d="M0 0h36v15H0z" fill="none" stroke="#827151" stroke-width=".25"/>
<path d="M0 13.5h36v1.5H0z" fill="#8b7a60"/><path d="M0 15h36v1H0z" fill="#b9ad96"/>
<rect x="3" y="8.4" width="30" height="1.6" fill="#40614c"/><rect x="12" y="10" width="5" height="2.9" fill="#525650"/>
<path d="M6.55 8.4v-4.2a1.45 1.45 0 0 1 2.9 0v4.2z" fill="#a94536"/>
<rect x="18.9" y="5.1" width="6.2" height="3.3" fill="#46443b"/><rect x="20.5" y="4.1" width="3" height="1" fill="#b98a44"/>
<path d="M17.5 1.2h9v2h-3v.9h-3v-.9h-3z" fill="#c9b997" stroke="#8c7c61" stroke-width=".23"/>
<path d="M0 3h6m4 0h6.7v2m10.6-2h8.7" class="line"/>
<path class="line" d="M39 0h3m-3 16h3m-1.5-16v16"/><text x="44" y="9" font-size="2.8" fill="#435271">16 mounted</text></g>
<g fill="#354435" font-size="2.8">
<text x="83" y="126">SECTION · 15 housing + 1 pad</text>
<text x="83" y="132">1.5 floor + 3.5 underside + 1.6 PCB = 6.6</text>
<text x="83" y="138">4.3 switch + guided cap and travel allowance</text>
<text x="14" y="150">Support the PCB behind the key row. Reserve 10 beyond the cable exit.</text>
<text x="14" y="157">Check lid flex, hand clearance and hinge sweep on the donor before drilling.</text>
</g>"##);
    svg(204., 165., &s)
}

pub fn generate(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::write(
        root.join("assets/sequencer-module.svg"),
        svg(WIDTH, DEPTH, &face()),
    )?;
    fs::write(
        root.join("assets/sequencer-pcb.svg"),
        svg(WIDTH, DEPTH, &board(false)),
    )?;
    fs::write(root.join("assets/sequencer-layout.svg"), drawing())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_envelopes_clear_pads_mounts_and_adjacent_keys() {
        let mut pads = Vec::new();
        for step in 0..16 {
            let x = FIRST + f64::from(step) * PITCH;
            for dy in [-1.27, 1.27] {
                pads.push((x, LED_Y + dy));
            }
            for dx in [-3.25, 3.25] {
                for dy in [-2.25, 2.25] {
                    pads.push((x + dx, KEY_Y + dy));
                }
            }
        }
        for &(x, y) in &pads {
            assert!(x - 0.85 > EDGE && x + 0.85 < WIDTH - EDGE);
            assert!(y - 0.85 > EDGE && y + 0.85 < DEPTH - EDGE);
            for (mx, my) in MOUNTS {
                assert!((x - mx).hypot(y - my) > 3.35);
            }
            for (_, cx, cy, w, h) in REVERSE {
                let dx = ((x - cx).abs() - w / 2.).max(0.);
                let dy = ((y - cy).abs() - h / 2.).max(0.);
                assert!(
                    dx.hypot(dy) >= 0.85,
                    "reverse courtyard overlaps a through-hole pad"
                );
            }
        }
        for (_, cx, cy, w, h) in REVERSE {
            assert!(cx - w / 2. >= EDGE && cx + w / 2. <= WIDTH - EDGE);
            assert!(cy - h / 2. >= EDGE && cy + h / 2. <= DEPTH - EDGE);
            for (mx, my) in MOUNTS {
                let dx = ((mx - cx).abs() - w / 2.).max(0.);
                let dy = ((my - cy).abs() - h / 2.).max(0.);
                assert!(dx.hypot(dy) > 2.5);
            }
        }
    }
}
