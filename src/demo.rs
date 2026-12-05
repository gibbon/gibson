// `gibson --demo [folder]`: a scripted tour for recording a trailer. Gibson flies
// itself through the city and shows off the lot (folders, pictures, video, search,
// themes, the LOOK effects, the garbage file) with captions, then stops.
// Any key stops it early. Settings it changes are put back afterwards.
//
// The script names towers in the demo folder (C:\gibson); a step whose tower
// isn't there is skipped.

use crate::preview::PvKind;
use crate::{settings, theme, viewer, Running, DEFAULT_MUSIC};
use std::time::Instant;

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // not every kind of step is in the script at any one time
enum Step {
    Wait(f32),
    Caption(&'static str, &'static str), // the caption bar: what's being shown, and a line on it
    Music,
    NextTrack,
    Track(&'static str), // play this track now
    AutoFly(f32),        // fly itself for this long
    FlyOn,               // fly itself, and go straight on to the next step
    FlyLevel,            // fly itself, level, at the height of the pictures on the towers
                         // (a small folder: round its towers, looking in)
    Speed(f32),          // flying speed (Home puts it back to normal)
    Home,                // back to the view over the city
    FlyTo(&'static str), // fly to (and select) the tower with this name
    Enter(&'static str), // into this folder, and wait for its city
    Up,                  // to the parent folder, and wait for its city
    Pick(PvKind),        // fly to (and select) the nearest picture / video here
    View,                // the viewer on it (as a double-click would), effect CLEAN, muted
    ViewerFx,            // the viewer's next effect
    NextItem,            // the viewer's next picture / video
    CloseViewer,
    TowerFx(i32),
    Theme(i32),
    Search(&'static str), // typed in, then Enter (fly to the best match)
    LookOpen(bool),
    Slide(usize, u32, f32), // LOOK slider k to a value, over seconds
    EnterSecret,           // into the garbage file (its alarm), and wait it out
}

use Step::*;

const SMOKE: usize = 0;
const COLOUR: usize = 1;
const HEIGHT: usize = 3;
const CRT: usize = 7;
const GLITCH: usize = 8;
const VIGNETTE: usize = 4;
const DARKNESS: usize = 5;
const SOFTNESS: usize = 9;

/// The demo's soundtrack: Voodoo People, then One Love from a minute in (both get
/// going fast). Near the end, another track from the soundtrack.
const VOODOO_PEOPLE: &str = "vpCTMddpQNs";
const ONE_LOVE: &str = "iohbzmcX6zg";
const SWITCH_AT: f32 = 60.0;
const END_TRACK: &str = "3pBQEbeUlRc"; // Open Up

const SCRIPT: &[Step] = &[
    // Over the city with the music on, flying itself through the smoke, and
    // showing the range as it goes: colour schemes, smoke, CRT, glitch.
    Music,
    Caption("GIBSON", "A 3D FILE BROWSER. YOUR FOLDERS, AS A CITY."),
    Wait(4.0),
    FlyOn,
    Wait(5.0),
    Caption("MAKE IT YOURS", "COLOUR SCHEMES (C) AND EFFECTS (L), ALL LIVE."),
    Wait(1.5),
    Theme(1),
    Wait(2.5),
    Theme(1),
    Wait(2.5),
    // CRT up, and down again.
    Caption("CRT", "AN OLD CURVED SCREEN: SCANLINES, SHADOW MASK, FLICKER."),
    Slide(CRT, 95, 1.5),
    Wait(2.0),
    Slide(CRT, 0, 1.5),
    Wait(1.0),
    Slide(CRT, 60, 1.0),
    // Glitch.
    Caption("GLITCH", "THE SIGNAL BREAKS UP."),
    Slide(GLITCH, 100, 0.6),
    Wait(3.0),
    Slide(GLITCH, 25, 0.6),
    Slide(CRT, 35, 0.8),
    // Darker and seedier, then light.
    Caption("VIGNETTE AND DARKNESS", "FROM SEEDY TO BRIGHT."),
    Theme(1),
    Slide(VIGNETTE, 100, 1.2),
    Slide(DARKNESS, 100, 1.2),
    Wait(1.5),
    Slide(VIGNETTE, 0, 1.2),
    Slide(DARKNESS, 0, 1.2),
    Wait(1.5),
    Slide(VIGNETTE, 70, 0.8),
    Slide(DARKNESS, 60, 0.8),
    // Smoke colour and height.
    Caption("SMOKE", "HOW MUCH, HOW HIGH, WHAT COLOUR."),
    Theme(-3),
    Slide(SMOKE, 100, 1.0),
    Slide(COLOUR, 30, 1.2),
    Slide(HEIGHT, 75, 1.2),
    Wait(2.0),
    Slide(COLOUR, 0, 0.6),
    Slide(HEIGHT, 30, 0.6),
    Slide(SMOKE, 50, 0.6),
    // Soft, then crisp.
    Caption("SOFTNESS", "A HAZY GLOW, OR SHARP."),
    Slide(SOFTNESS, 100, 1.0),
    Wait(1.5),
    Slide(SOFTNESS, 0, 1.0),
    Wait(1.0),
    Slide(SOFTNESS, 40, 0.6),
    Wait(1.5),
    // Into the pictures.
    Home,
    Wait(2.5),
    Caption("FOLDERS", "FLY INTO ONE TO OPEN IT."),
    FlyTo("pics"),
    Wait(2.0),
    Enter("pics"),
    Wait(1.0),
    Caption("PICTURES", "THEY SHOW ON THEIR TOWERS."),
    FlyLevel,
    Wait(9.0),
    Caption("PICTURES", "DOUBLE-CLICK ONE TO OPEN IT."),
    Pick(PvKind::Image),
    Wait(3.0),
    View,
    Caption("THE VIEWER", "[ AND ] STEP THROUGH THE PICTURES. E CHANGES THE EFFECT."),
    Wait(2.5),
    ViewerFx,
    Wait(2.0),
    NextItem,
    Wait(2.0),
    ViewerFx,
    Wait(2.0),
    NextItem,
    Wait(2.0),
    ViewerFx,
    Wait(2.0),
    NextItem,
    Wait(2.0),
    ViewerFx,
    Wait(2.0),
    ViewerFx,
    Wait(2.0),
    CloseViewer,
    Up,
    Wait(1.0),
    // Videos playing on their towers, through the tower effects.
    Caption("VIDEO", "VIDEOS PLAY ON THEIR TOWERS AS YOU FLY PAST."),
    FlyTo("vids"),
    Wait(2.0),
    Enter("vids"),
    // Stop among the videos while their previews load, then past them, slowly.
    Pick(PvKind::Video),
    Wait(6.0),
    Speed(13.0),
    FlyLevel,
    Wait(14.0),
    Caption("TOWER EFFECTS", "T CHANGES HOW THE PICTURES ON THE TOWERS LOOK."),
    TowerFx(1),
    Wait(3.5),
    TowerFx(1),
    Wait(3.5),
    TowerFx(-2),
    Wait(2.0),
    Caption("PLAYING A VIDEO", "DOUBLE-CLICK ONE TO PLAY IT."),
    Pick(PvKind::Video), // the nearest, unless this one's here:
    FlyTo("Mike.Judge's.Beavis.and.Butt-Head.S03E23.Oldholio.1080p.HULU.WEB-DL.AAC2.0.H.264-NTb.mkv"),
    Wait(3.0),
    View,
    Caption("PLAYING A VIDEO", "E CHANGES THE EFFECT, LIVE, AS IT PLAYS."),
    Wait(3.0),
    ViewerFx,
    Wait(2.5),
    ViewerFx,
    Wait(2.5),
    ViewerFx,
    Wait(2.5),
    ViewerFx,
    Wait(2.5),
    ViewerFx,
    Wait(2.5),
    CloseViewer,
    Up,
    Wait(1.0),
    // Search.
    Caption("SEARCH", "PRESS / AND TYPE. MATCHES LIGHT UP, ENTER FLIES TO THE BEST."),
    Wait(1.5),
    Search("manifesto"),
    Wait(4.0),
    // The LOOK panel, live.
    Home,
    Wait(2.0),
    LookOpen(true),
    Caption("THE LOOK", "L OPENS LIVE SLIDERS FOR THE ATMOSPHERE."),
    Wait(2.0),
    // (the effects were shown in the opening flight: here just the panel, and one sweep)
    Caption("THE LOOK", "EVERY EFFECT YOU'VE SEEN IS A SLIDER HERE."),
    Slide(COLOUR, 62, 2.0),
    Wait(1.0),
    Slide(COLOUR, 0, 1.0),
    Wait(1.0),
    LookOpen(false),
    // The garbage file.
    Home,
    Caption("SOMETHING HIDDEN", "SEARCH FOR THE GARBAGE FILE..."),
    Wait(2.5),
    Search("garbage"),
    Wait(3.5),
    Caption("THE GARBAGE FILE", "...AND TRY TO COPY IT."),
    EnterSecret,
    Wait(1.0),
    // The radio, and out.
    Caption("PIRATE RADIO", "THE SOUNDTRACK PLAYS IN THE CORNER. M ON / OFF, N NEXT TRACK."),
    Track(END_TRACK),
    Home,
    Wait(5.0),
    Caption("HACK THE PLANET", "GIBSON. FREE FOR WINDOWS, MAC AND LINUX: GITHUB.COM/GIBBON/GIBSON"),
    Wait(7.0),
];

pub struct Demo {
    pub waiting: bool,    // ready, for Space / Enter (time to point a recorder at the window)
    step: usize,
    since: Instant,       // the current step started
    started: bool,        // the current step has done its opening move
    from: u32,            // Slide: the slider's value when it started
    caption: Option<(&'static str, &'static str, Instant)>, // showing, since
    start: Instant,       // the demo began
    root: std::path::PathBuf, // the demo's folder
    into: Option<std::path::PathBuf>, // Enter: the folder going into
    switched: bool,       // on to the second track
    saved: settings::Settings, // to put back afterwards
}

impl Demo {
    pub fn new(saved: settings::Settings, root: std::path::PathBuf) -> Demo {
        Demo { waiting: true, root, into: None, step: 0, since: Instant::now(), started: false, from: 0, caption: None, start: Instant::now(), switched: false, saved }
    }

    /// Go (Space / Enter on the ready screen): the clock starts now.
    pub fn go(&mut self) {
        log::info!("demo: started");
        self.waiting = false;
        self.since = Instant::now();
        self.start = Instant::now();
    }

    /// For the HUD: the caption, its line typed out so far, and the cursor blinking.
    pub fn caption(&self) -> Option<(String, String, usize, bool)> {
        if self.waiting {
            let line = "SPACE OR ENTER TO START. ESC TO CANCEL.";
            return Some(("DEMO READY".into(), line.into(), line.len(), true));
        }
        let (title, line, since) = self.caption?;
        let t = since.elapsed().as_secs_f32();
        let shown = ((t - 0.3).max(0.0) * 40.0) as usize; // 40 letters a second
        Some((title.to_string(), line.to_string(), shown, (t * 2.5) as u32 % 2 == 0))
    }
}

impl Running {
    /// Runs the demo's current step; on to the next when it's done.
    pub(crate) fn demo_tick(&mut self) {
        let Some(d) = &self.demo else { return };
        if d.waiting {
            return;
        }
        if !d.switched && d.start.elapsed().as_secs_f32() >= SWITCH_AT {
            if let Some((r, ..)) = &self.radio {
                r.play(ONE_LOVE);
            }
            if let Some(d) = &mut self.demo {
                d.switched = true;
            }
        }
        let Some(d) = &self.demo else { return };
        let Some(&step) = SCRIPT.get(d.step) else {
            self.demo_stop();
            self.quit = true; // played to the end: out (a key stopping it stays in)
            return;
        };
        let (t, first) = (d.since.elapsed().as_secs_f32(), !d.started);
        if first {
            log::info!("demo: {step:?}");
        }
        if let Some(d) = &mut self.demo {
            d.started = true;
        }
        if self.demo_do(step, t, first) {
            if let Some(d) = &mut self.demo {
                d.step += 1;
                d.since = Instant::now();
                d.started = false;
            }
        }
    }

    /// One step: its opening move (`first`), then true once it's done.
    fn demo_do(&mut self, step: Step, t: f32, first: bool) -> bool {
        let ready = self.loading.is_none() && self.city.is_some() && self.city_since.elapsed().as_secs_f32() > 1.0;
        match step {
            Wait(s) => t >= s,
            Caption(title, line) => {
                if let Some(d) = &mut self.demo {
                    d.caption = Some((title, line, Instant::now()));
                }
                true
            }
            Music => {
                self.music = None;
                self.radio = None;
                self.start_radio_with(DEFAULT_MUSIC, &[VOODOO_PEOPLE]);
                true
            }
            NextTrack => {
                if self.radio.is_some() {
                    self.next_track();
                }
                true
            }
            Track(id) => {
                if let Some((r, ..)) = &self.radio {
                    r.play(id);
                }
                true
            }
            AutoFly(s) => {
                if first && self.autofly.is_none() {
                    self.toggle_autofly();
                }
                if t >= s {
                    self.autofly = None;
                    return true;
                }
                false
            }
            FlyOn => {
                if self.autofly.is_none() {
                    self.toggle_autofly();
                }
                true
            }
            FlyLevel => {
                if self.autofly.is_none() {
                    self.toggle_autofly();
                }
                // The pictures are high on their towers: the middle of a tower's top square.
                let h = self.city.as_ref().and_then(|c| {
                    let mut hs: Vec<f32> =
                        c.towers.iter().filter(|t| t.pv_kind.is_some()).map(|t| t.size.y - t.size.x * 0.5).collect();
                    hs.sort_by(f32::total_cmp);
                    hs.get(hs.len() / 2).copied()
                });
                let pos = self.camera.pos;
                if let (Some(af), Some(h), Some(city)) = (&mut self.autofly, h, &self.city) {
                    af.level = Some(h.max(4.0));
                    af.side = 0.6; // looking at the towers going by, not down the street
                    if city.cols < 4 || city.rows < 4 {
                        af.orbit(city, pos, h.max(4.0));
                        log::info!("demo: circling the towers");
                    }
                    log::info!("demo: flying level at {:.1}", h.max(4.0));
                }
                true
            }
            Speed(v) => {
                self.camera.speed = v;
                true
            }
            Home => {
                self.home_camera();
                true
            }
            FlyTo(name) => {
                if let Some(i) = self.demo_tower(name) {
                    self.fly_to(i);
                    self.selected = Some(i);
                }
                true
            }
            Enter(name) => {
                if first {
                    match self.demo_tower(name) {
                        Some(i) => {
                            self.enter(i);
                            if let Some(d) = &mut self.demo {
                                d.into = self.city.as_ref().map(|c| c.towers[i].entry.path.clone());
                            }
                        }
                        None => return true,
                    }
                }
                let there = self.path.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name));
                // Not in yet (the flight in was interrupted?): just open it.
                if !there && t > 6.0 && self.loading.is_none() {
                    if let Some(p) = self.demo.as_mut().and_then(|d| d.into.take()) {
                        log::info!("demo: opening {} directly", p.display());
                        self.load(p, false);
                    }
                }
                (there && ready) || t > 20.0
            }
            Up => {
                // Back to the demo's folder (wherever we've got to).
                let root = self.demo.as_ref().map(|d| d.root.clone());
                if first {
                    self.autofly = None;
                    match &root {
                        Some(r) if *r != self.path => self.load(r.clone(), false),
                        _ => return true,
                    }
                }
                (!first && ready) || t > 15.0
            }
            Pick(kind) => {
                let pos = self.camera.pos;
                let near = self.city.as_ref().and_then(|c| {
                    let ok = |i: &usize| c.towers[*i].pv_kind == Some(kind) && c.towers[*i].layer.is_some();
                    (0..c.towers.len()).filter(ok).min_by(|&a, &b| {
                        c.towers[a].base.distance_squared(pos).total_cmp(&c.towers[b].base.distance_squared(pos))
                    })
                });
                if let Some(i) = near {
                    self.fly_to(i);
                    self.selected = Some(i);
                }
                true
            }
            View => {
                let pick = self.selected.or_else(|| self.city.as_ref()?.towers.iter().position(|t| t.pv_kind.is_some()));
                if let Some(i) = pick {
                    self.autofly = None;
                    self.set_effect(0);
                    self.view_tower(i);
                    if let Some(v) = &mut self.viewer {
                        if !v.muted {
                            v.toggle_mute(); // the soundtrack plays on
                        }
                    }
                }
                true
            }
            NextItem => {
                let screen = self.renderer.size();
                if let Some(v) = &mut self.viewer {
                    v.step(1, screen);
                    if !v.muted {
                        v.toggle_mute();
                    }
                }
                true
            }
            ViewerFx => {
                if self.viewer.is_some() {
                    self.set_effect(self.effect + 1);
                    self.say(&format!("EFFECT: {}", viewer::EFFECTS[self.effect]), false);
                }
                true
            }
            CloseViewer => {
                self.viewer = None;
                true
            }
            TowerFx(by) => {
                self.step_tower_fx(by);
                true
            }
            Theme(by) => {
                self.step_theme(by);
                true
            }
            Search(text) => {
                if first {
                    self.autofly = None;
                    self.open_search();
                }
                // Typed at about 8 letters a second, then Enter.
                let typed = ((t / 0.13) as usize).min(text.len());
                let have = self.search.as_ref().map_or(0, String::len);
                if have < typed {
                    self.search = Some(text[..typed].to_string());
                    self.update_matches();
                }
                if typed == text.len() && t > text.len() as f32 * 0.13 + 0.8 {
                    self.match_next = 0;
                    self.next_match();
                    self.close_search();
                    return true;
                }
                false
            }
            LookOpen(open) => {
                self.look_open = open;
                true
            }
            Slide(k, to, secs) => {
                if first {
                    let from = self.settings.look[k];
                    if let Some(d) = &mut self.demo {
                        d.from = from;
                    }
                }
                let from = self.demo.as_ref().map_or(0, |d| d.from) as f32;
                let f = (t / secs).clamp(0.0, 1.0);
                let f = f * f * (3.0 - 2.0 * f);
                self.settings.look[k] = (from + (to as f32 - from) * f).round() as u32;
                self.apply_look();
                t >= secs
            }
            EnterSecret => {
                if first {
                    match self.city.as_ref().and_then(|c| c.secret) {
                        Some(i) => self.enter(i),
                        None => return true,
                    }
                }
                t > 1.0 && self.hack.is_none()
            }
        }
    }

    /// The tower here with this name (any case).
    fn demo_tower(&self, name: &str) -> Option<usize> {
        let city = self.city.as_ref()?;
        city.towers.iter().position(|t| t.entry.name.eq_ignore_ascii_case(name))
    }

    /// The demo's over (or a key stopped it): settings back as they were.
    pub(crate) fn demo_stop(&mut self) {
        let Some(d) = self.demo.take() else { return };
        log::info!("demo: end");
        self.autofly = None;
        self.look_open = false;
        self.close_search();
        self.settings = d.saved;
        self.effect = self.settings.viewer_fx;
        self.renderer.tower_fx = self.settings.tower_fx as u32;
        self.renderer.theme = self.settings.theme.min(theme::THEMES.len() - 1);
        self.apply_look();
        settings::save(&self.settings);
        self.window.set_cursor_visible(true);
    }
}
