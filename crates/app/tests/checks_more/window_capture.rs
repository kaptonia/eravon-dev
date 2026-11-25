use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use app::lang::{fill1, t, Key};
use app::nav::{Place, Step, View};
use eravon_ui::egui;
use super::vault_open;


fn probe_shell(ctx: &egui::Context) -> app::shell::Shell {
    vault_open();
    app::shell::Shell::boot(eravon_ui::skin::dress(ctx))
}

fn failed_read() -> app::fault::Fault {
    app::fault::Fault::known(app::fault::Known::Unreachable, "http://node.invalid".to_string())
}

fn head_of(k: Key) -> String {
    t(k).split("{0}").next().unwrap_or("").to_string()
}

const SEVEN_WEI: &str = "0.000000000000000007";

type Frame = Vec<(String, egui::Rect)>;

#[derive(Clone, Default)]
struct Seen {
    frames: Arc<Mutex<Vec<Frame>>>,
    release_on: Option<String>,
    released: Arc<AtomicBool>,
    returned: Arc<AtomicBool>,
}

struct Capture {
    seen: Seen,
    synced: bool,
}

fn texts_in(s: &egui::Shape, out: &mut Frame) {
    match s {
        egui::Shape::Text(x) => out.push((x.galley.job.text.clone(), x.visual_bounding_rect())),
        egui::Shape::Vec(v) => v.iter().for_each(|x| texts_in(x, out)),
        _ => {}
    }
}

impl egui::Plugin for Capture {
    fn debug_name(&self) -> &'static str {
        "wc-capture"
    }

    fn input_hook(&mut self, _input: &mut egui::RawInput) {
        if self.seen.released.load(Ordering::SeqCst) && !self.synced {
            let from = std::time::Instant::now();
            while !self.seen.returned.load(Ordering::SeqCst) {
                assert!(from.elapsed() < std::time::Duration::from_secs(20), "the held task never returned");
                std::thread::yield_now();
            }
            self.synced = true;
        }
    }

    fn output_hook(&mut self, output: &mut egui::FullOutput) {
        let mut frame = Vec::new();
        for c in &output.shapes {
            texts_in(&c.shape, &mut frame);
        }
        if let Some(w) = &self.seen.release_on {
            if frame.iter().any(|(t, _)| t == w) {
                self.seen.released.store(true, Ordering::SeqCst);
            }
        }
        self.seen.frames.lock().unwrap().push(frame);
    }
}

fn dressed() -> egui::Context {
    let ctx = egui::Context::default();
    let _ = eravon_ui::skin::dress(&ctx);
    ctx
}

fn watched(seen: &Seen) -> egui::Context {
    let ctx = dressed();
    ctx.add_plugin(Capture { seen: seen.clone(), synced: false });
    ctx
}

fn last_frame(seen: &Seen) -> Frame {
    seen.frames.lock().unwrap().last().cloned().unwrap_or_default()
}

fn drawn(f: &Frame, text: &str) -> bool {
    f.iter().any(|(t, _)| t == text)
}

fn click(at: egui::Pos2) -> Vec<(f64, Vec<egui::Event>)> {
    let press = |down| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed: down, modifiers: Default::default() };
    vec![(0.1, vec![egui::Event::PointerMoved(at)]), (0.1, vec![press(true), press(false)]), (0.1, vec![egui::Event::PointerGone])]
}

fn idle(n: usize) -> Vec<(f64, Vec<egui::Event>)> {
    (0..n).map(|_| (0.1, Vec::new())).collect()
}

const W: f32 = 1180.0;
const H: f32 = 760.0;
const GWEI: u64 = 1_000_000_000;
const TX: &str = "0x00000000000000000000000000000000000000000000000000000000000000b1";



fn bump_said(shell: &app::shell::Shell) -> Vec<String> {
    use app::fault::Known;
    shell.faults.iter().filter(|f| matches!(f.which(), Some(Known::QueueEmpty | Known::GasNotShown)) && f.raw().contains(TX)).map(|f| f.raw()).collect()
}






