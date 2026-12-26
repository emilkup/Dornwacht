mod art;
mod game;
mod music;
mod sky;
mod sound;
mod ui;
use game::{Book, DT, Effect, Game, Phase, Tile, flight::Route};
use macroquad::prelude::*;
use sound::{Cue, Sounds};
use std::path::PathBuf;

#[derive(PartialEq, Clone, Copy, Debug)]
enum Menu {
    Title,
    Play,
    Pause,
    Maps,
    Confirm(usize),
    Result,
}
#[derive(Clone, Copy, Debug)]
enum Action {
    Enter,
    Title,
    Browse(usize),
    Fire,
    Cast(Vec2),
    Dragon,
    Trace(Vec2),
    Pause,
    Maps,
    Load(usize),
    Confirm,
    Back,
    Start,
    Speed,
    Audio,
    Music,
    Fullscreen,
    Pick(usize),
    Board(Tile),
    Deselect,
    Upgrade,
    Sell,
    Aim,
}
struct App {
    game: Game,
    menu: Menu,
    before_maps: Menu,
    browsing: usize,
    casting: bool,
    route: Option<Route>,
    meteor: Option<(Vec2, f32)>,
    speed: usize,
    sound: bool,
    music: bool,
    fullscreen: bool,
    selected: Option<usize>,
    inspected: Option<usize>,
    elapsed: f32,
    clock: f32,
    fx: Vec<(Effect, f32)>,
    stars: Vec<u8>,
    save: Option<PathBuf>,
    notice: Option<(String, f32)>,
    cue: Option<Cue>,
    next_hit_sound: f32,
}
fn save_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let subdir = if cfg!(target_os = "macos") {
        "Library/Application Support/Dornwacht"
    } else {
        ".dornwacht"
    };
    Some(PathBuf::from(home).join(subdir).join("stars.json"))
}
impl App {
    fn new(book: &Book, save: Option<PathBuf>) -> Self {
        let mut stars: Vec<u8> = save
            .as_ref()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or_default();
        stars.resize(book.levels.len(), 0);
        let [sound, music] = save
            .as_ref()
            .and_then(|path| std::fs::read(path.with_file_name("audio.json")).ok())
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or([true, true]);
        Self {
            game: Game::new(book, 0),
            menu: Menu::Title,
            before_maps: Menu::Title,
            browsing: 0,
            casting: false,
            route: None,
            meteor: None,
            speed: 1,
            sound,
            music,
            fullscreen: false,
            selected: Some(0),
            inspected: None,
            elapsed: 0.,
            clock: 0.,
            fx: vec![],
            stars,
            save,
            notice: None,
            cue: None,
            next_hit_sound: 0.,
        }
    }
    fn save_stars(&mut self, book: &Book) {
        let best = &mut self.stars[self.game.level];
        *best = (*best).max(self.game.stars(book));
        if let Some(path) = &self.save {
            let result = std::fs::create_dir_all(path.parent().unwrap())
                .and_then(|_| std::fs::write(path, serde_json::to_vec(&self.stars).unwrap()));
            if result.is_err() {
                self.notify("Sterne konnten nicht gespeichert werden");
            }
        }
    }
    fn notify(&mut self, msg: &str) {
        self.notice = Some((msg.to_owned(), 2.));
    }
    fn load(&mut self, book: &Book, i: usize) {
        self.game = Game::new(book, i);
        self.menu = Menu::Play;
        self.inspected = None;
        self.selected = Some(0);
        self.elapsed = 0.;
        self.speed = 1;
        self.fx.clear();
        self.notice = None;
        self.casting = false;
        self.meteor = None;
        self.route = None;
    }
    fn drag(&mut self, p: Vec2, released: bool) {
        let Some(route) = &mut self.route else {
            return;
        };
        if !route.started() {
            return;
        }
        route.push(p);
        if released {
            if self.game.launch(std::mem::take(route)) {
                self.route = None;
                self.cue = Some(Cue::Flight);
                self.notice = None;
            } else {
                self.notify("Zieh eine längere Flugbahn");
            }
        }
    }
    fn handle(&mut self, action: Action, book: &Book) {
        use Action::*;
        if matches!(action, Pause | Maps | Load(_) | Title | Pick(_) | Deselect) {
            self.route = None;
            self.casting = false;
        }
        let g = &mut self.game;
        if matches!(
            action,
            Pick(_)
                | Pause
                | Maps
                | Browse(_)
                | Audio
                | Music
                | Fullscreen
                | Back
                | Aim
                | Dragon
                | Fire
                | Load(_)
        ) {
            self.cue = Some(Cue::Select);
        }
        match action {
            Title => self.menu = Menu::Title,
            Enter => {
                self.menu = Menu::Play;
                self.cue = Some(Cue::Clear);
            }
            Fullscreen => {
                self.fullscreen = !self.fullscreen;
                set_fullscreen(self.fullscreen);
            }
            Audio | Music => {
                if matches!(action, Audio) {
                    self.sound = !self.sound;
                } else {
                    self.music = !self.music;
                }
                if let Some(path) = &self.save {
                    let result = std::fs::create_dir_all(path.parent().unwrap()).and_then(|_| {
                        std::fs::write(
                            path.with_file_name("audio.json"),
                            serde_json::to_vec(&[self.sound, self.music]).unwrap(),
                        )
                    });
                    if result.is_err() {
                        self.notify("Toneinstellungen nicht gespeichert");
                    }
                }
            }
            Back => {
                self.menu = match self.menu {
                    Menu::Title => Menu::Title,
                    Menu::Play if self.casting || self.route.is_some() => {
                        self.route = None;
                        self.casting = false;
                        Menu::Play
                    }
                    Menu::Play => {
                        if self.inspected.take().is_some() || self.selected.take().is_some() {
                            Menu::Play
                        } else {
                            Menu::Pause
                        }
                    }
                    Menu::Maps => self.before_maps,
                    Menu::Result => Menu::Result,
                    _ => Menu::Play,
                };
            }
            Maps => {
                self.before_maps = self.menu;
                self.browsing = g.level;
                self.menu = Menu::Maps;
            }
            Browse(i) => self.browsing = i,
            Load(i) => {
                if !g.finished() && (g.wave > 0 || !g.towers.is_empty()) {
                    self.menu = Menu::Confirm(i);
                } else {
                    self.load(book, i);
                }
            }
            Confirm => {
                if let Menu::Confirm(i) = self.menu {
                    self.load(book, i);
                }
            }
            Pause if self.menu == Menu::Pause => self.menu = Menu::Play,
            _ if self.menu != Menu::Play => {}
            Pause => self.menu = Menu::Pause,
            Speed => self.speed = self.speed % 3 + 1,
            Dragon => {
                if g.phase != Phase::Running {
                    self.notify("Erst die Welle starten");
                } else if g.flight_used {
                    self.notify("In der nächsten Welle wieder bereit");
                } else {
                    self.route = if self.route.is_some() {
                        None
                    } else {
                        Some(Route::default())
                    };
                    self.casting = false;
                    self.inspected = None;
                    self.selected = None;
                    self.notice = None;
                }
            }
            Trace(p) => {
                if let Some(route) = &mut self.route {
                    route.push(p);
                }
            }
            Fire => {
                if g.phase != Phase::Running {
                    self.notify("Erst die Welle starten");
                } else if g.meteor_cooldown > 0. {
                    self.notify("Meteor lädt noch auf");
                } else {
                    self.route = None;
                    self.casting = !self.casting;
                    self.inspected = None;
                    self.selected = None;
                    self.notice = None;
                }
            }
            Cast(p) => {
                if self.casting && g.meteor(book, p) {
                    self.casting = false;
                    self.meteor = Some((p, 0.));
                    self.cue = Some(Cue::Meteor);
                    self.notice = None;
                } else {
                    self.notify("Ziele auf einen Gegner");
                }
            }
            Pick(i) => {
                self.casting = false;
                self.selected = Some(i);
                self.inspected = None;
                self.notice = None;
            }
            Deselect => {
                self.casting = false;
                self.selected = None;
                self.inspected = None;
            }
            Start => {
                if g.phase == Phase::Ready {
                    g.start(book);
                    self.cue = Some(Cue::Wave);
                    self.notice = None;
                }
            }
            Board(tile) => {
                if let Some(i) = g.tower_at(tile) {
                    self.inspected = Some(i);
                    self.selected = None;
                    self.notice = None;
                } else if let Some(k) = self.selected {
                    if !book.levels[g.level].buildable(tile) {
                        self.notify("Halte den Weg zur Burg frei");
                    } else if g.build(book, tile, k) {
                        self.cue = Some(Cue::Build);
                        self.notice = None;
                    } else {
                        self.notify("Zu wenig Gold");
                    }
                } else {
                    self.inspected = None;
                }
            }
            Upgrade => {
                if let Some(i) = self.inspected {
                    if g.upgrade(book, i) {
                        self.cue = Some(Cue::Build);
                        self.notice = None;
                    } else if g.towers[i].rank < 3 {
                        self.notify("Zu wenig Gold");
                    }
                }
            }
            Sell => {
                if let Some(i) = self.inspected.take() {
                    g.sell(i);
                    self.cue = Some(Cue::Build);
                    self.notice = None;
                }
            }
            Aim => {
                if let Some(i) = self.inspected {
                    let t = &mut g.towers[i];
                    t.aim = t.aim.next();
                }
            }
        }
    }
    fn advance(&mut self, book: &Book, dt: f32) {
        if let Some((_, time)) = &mut self.notice {
            *time -= dt;
            if *time <= 0. {
                self.notice = None;
            }
        }
        if matches!(self.menu, Menu::Play | Menu::Title | Menu::Maps) {
            self.clock += dt;
        }
        if self.menu != Menu::Play {
            return;
        }
        if let Some((_, t)) = &mut self.meteor {
            *t += dt;
            if *t > 0.72 {
                self.meteor = None;
            }
        }
        for (_, t) in &mut self.fx {
            *t += dt;
        }
        self.fx.retain(|(_, t)| *t < 0.85);
        if self.game.phase != Phase::Running {
            return;
        }
        let drawing = self.route.as_ref().is_some_and(Route::started);
        self.elapsed += dt * if drawing { 0.30 } else { self.speed as f32 };
        while self.elapsed >= DT {
            self.elapsed -= DT;
            self.game.tick(book);
            for e in self.game.effects.drain(..) {
                if matches!(e, Effect::Leak(..)) {
                    self.cue = Some(Cue::Leak);
                }
                if let Effect::Hit(_, kind) = e
                    && self.clock >= self.next_hit_sound
                    && self.cue.is_none()
                {
                    self.cue = Some([Cue::Arrow, Cue::Cannon, Cue::Ice, Cue::Spark][kind]);
                    self.next_hit_sound = self.clock + 0.12;
                }
                self.fx.push((e, 0.));
            }
            if self.game.phase != Phase::Running {
                self.elapsed = 0.;
                self.casting = false;
                self.route = None;
                match self.game.phase {
                    Phase::Victory => {
                        self.menu = Menu::Result;
                        self.cue = Some(Cue::Victory);
                        self.save_stars(book);
                    }
                    Phase::Defeat => {
                        self.menu = Menu::Result;
                        self.cue = Some(Cue::Defeat);
                    }
                    _ => {
                        self.cue = Some(Cue::Clear);
                        self.notify("Welle abgewehrt");
                    }
                }
                break;
            }
        }
    }
}
fn keyboard(app: &App) -> Option<Action> {
    use Action::*;
    if is_key_pressed(KeyCode::F)
        || is_key_pressed(KeyCode::F11)
        || (app.menu == Menu::Title && app.fullscreen && is_key_pressed(KeyCode::Escape))
    {
        return Some(Fullscreen);
    }
    if is_key_pressed(KeyCode::M) {
        return Some(Audio);
    }
    if is_key_pressed(KeyCode::N) {
        return Some(Music);
    }
    if app.menu == Menu::Maps {
        if is_key_pressed(KeyCode::Left) {
            return Some(Browse(
                (app.browsing + app.stars.len() - 1) % app.stars.len(),
            ));
        }
        if is_key_pressed(KeyCode::Right) {
            return Some(Browse((app.browsing + 1) % app.stars.len()));
        }
        if is_key_pressed(KeyCode::Enter) {
            return Some(Load(app.browsing));
        }
    }
    if app.menu == Menu::Title {
        if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter) {
            return Some(Enter);
        }
        if is_key_pressed(KeyCode::L) {
            return Some(Maps);
        }
    }
    if is_key_pressed(KeyCode::Escape) {
        return Some(Back);
    }
    if app.menu == Menu::Pause && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::P)) {
        return Some(Pause);
    }
    if app.menu != Menu::Play {
        return None;
    }
    if is_mouse_button_pressed(MouseButton::Right) {
        return Some(Deselect);
    }
    for (key, action) in [
        (KeyCode::Key1, Pick(0)),
        (KeyCode::Key2, Pick(1)),
        (KeyCode::Key3, Pick(2)),
        (KeyCode::Key4, Pick(3)),
        (
            KeyCode::Space,
            if app.game.phase == Phase::Ready {
                Start
            } else {
                Pause
            },
        ),
        (KeyCode::P, Pause),
        (KeyCode::Q, Fire),
        (KeyCode::E, Dragon),
        (KeyCode::Tab, Speed),
        (KeyCode::L, Maps),
        (KeyCode::U, Upgrade),
        (KeyCode::R, Load(app.game.level)),
    ] {
        if is_key_pressed(key) {
            return Some(action);
        }
    }
    None
}
// AppKit can also change the mode from the green window button. Read its
// state so the in-game control still does the right thing afterwards.
#[cfg(target_os = "macos")]
fn mac_fullscreen() -> bool {
    use objc_rs::{msg_send, runtime::Object, sel, sel_impl};
    const FULL_SCREEN: usize = 1 << 14;
    let view = macroquad::miniquad::window::apple_view();
    if view.is_null() {
        return false;
    }
    // SAFETY: Called only on the main thread during the frame loop. Miniquad
    // owns the live NSView. Both accessors return borrowed values or scalars.
    unsafe {
        let window: *mut Object = msg_send![view, window];
        if window.is_null() {
            return false;
        }
        let mask: usize = msg_send![window, styleMask];
        mask & FULL_SCREEN != 0
    }
}
fn config() -> Conf {
    // Miniquad otherwise sets its own logo after macOS has loaded the bundle.
    let bundled = cfg!(target_os = "macos")
        && std::env::current_exe().is_ok_and(|path| path.ends_with("Contents/MacOS/Dornwacht"));
    Conf {
        icon: (!bundled).then(art::window_icon),
        window_title: "Dornwacht".to_owned(),
        window_width: 1120,
        window_height: 770,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4,
        ..Default::default()
    }
}
#[macroquad::main(config)]
async fn main() {
    let book = Book::load();
    let mut app = App::new(&book, save_path());
    let assets = ui::Assets::new(&book);
    let sounds = Sounds::new().await;
    let mut music = music::Music::new().await;
    loop {
        let dt = get_frame_time().clamp(0., 0.1);
        #[cfg(target_os = "macos")]
        {
            app.fullscreen = mac_fullscreen();
        }
        let camera = ui::camera();
        let mouse = camera.screen_to_world(Vec2::from(mouse_position()));
        clear_background(art::rgb(0x0b121a));
        set_camera(&camera);
        let click = ui::draw(&assets, &book, &app, mouse);
        if let Some(a) = keyboard(&app).or(click) {
            app.handle(a, &book);
        }
        if app.menu == Menu::Play {
            app.drag(
                ui::to_board(mouse),
                !is_mouse_button_down(MouseButton::Left),
            );
        }
        app.advance(&book, dt);
        let scene = match app.menu {
            Menu::Title => None,
            Menu::Maps => Some(app.browsing),
            _ => Some(app.game.level),
        };
        let battle = app.menu == Menu::Play && app.game.phase == Phase::Running;
        music.update(scene, battle, app.music, dt);
        if let Some(cue) = app.cue.take()
            && app.sound
        {
            sounds.play(cue);
        }
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pause_and_selection_are_safe() {
        let b = Book::load();
        let mut a = App::new(&b, None);
        for action in [
            Action::Enter,
            Action::Board((2, 1)),
            Action::Board((2, 1)),
            Action::Upgrade,
            Action::Start,
            Action::Pause,
        ] {
            a.handle(action, &b);
        }
        a.advance(&b, 0.1);
        assert!(a.game.enemies.is_empty());
        a.handle(Action::Pause, &b);
        a.advance(&b, 0.1);
        assert_eq!(a.game.enemies.len(), 1);
        a.handle(Action::Maps, &b);
        a.handle(Action::Load(2), &b);
        assert_eq!(a.menu, Menu::Confirm(2));
        a.handle(Action::Confirm, &b);
        assert!(a.game.towers.is_empty() && a.inspected.is_none());
        assert_eq!(a.game.level, 2);
    }
    #[test]
    fn best_score_persists_without_replacing_a_better_run() {
        let b = Book::load();
        let path =
            std::env::temp_dir().join(format!("dornwacht-stars-{}.json", std::process::id()));
        let mut a = App::new(&b, Some(path.clone()));
        a.load(&b, 1);
        a.game.phase = Phase::Victory;
        a.save_stars(&b);
        a.game.lives = 1;
        a.save_stars(&b);
        let fresh = App::new(&b, Some(path.clone()));
        assert_eq!(fresh.stars, [0, 3, 0, 0, 0, 0]);
        std::fs::remove_file(path).unwrap();
    }
    #[test]
    fn maps_and_meteor_input() {
        let b = Book::load();
        let mut a = App::new(&b, None);
        for action in [
            Action::Maps,
            Action::Browse(3),
            Action::Load(3),
            Action::Fire,
        ] {
            a.handle(action, &b);
        }
        assert!(!a.casting);
        a.handle(Action::Start, &b);
        a.advance(&b, 0.07);
        a.handle(Action::Fire, &b);
        assert!(a.casting);
        a.handle(Action::Cast(a.game.enemies[0].pos), &b);
        assert!(a.meteor.is_some());
        assert!(!a.casting);
        a.handle(Action::Maps, &b);
        let before = a.game.meteor_cooldown;
        a.advance(&b, 0.1);
        assert_eq!(a.game.meteor_cooldown, before);
        a.handle(Action::Back, &b);
        assert_eq!(a.menu, Menu::Play);
    }
    #[test]
    fn trace_freezes_motion_once_and_resets_only_on_the_next_wave() {
        let b = Book::load();
        let mut a = App::new(&b, None);
        a.load(&b, 0);
        let spawn = game::center(b.levels[0].path[0]);
        for action in [Action::Start, Action::Dragon, Action::Trace(spawn)] {
            a.handle(action, &b);
        }
        a.drag(spawn, true);
        assert!(a.route.is_some() && !a.game.flight_used);
        a.handle(Action::Trace(spawn), &b);
        a.drag(spawn + vec2(2., 0.), false);
        a.handle(Action::Pause, &b);
        a.drag(spawn + vec2(2., 0.), true);
        assert!(a.route.is_none() && !a.game.flight_used);
        for action in [
            Action::Pause,
            Action::Fire,
            Action::Dragon,
            Action::Trace(spawn),
        ] {
            a.handle(action, &b);
        }
        assert!(!a.casting);
        a.drag(spawn + vec2(3.5, 0.), false);
        a.drag(spawn, true);
        assert!(a.game.flight_used && a.route.is_none());
        for _ in 0..3 {
            a.advance(&b, 0.1);
        }
        let at = a.game.enemies[0].distance;
        let frozen = a.game.enemies[0].frozen;
        assert!(frozen > 1.8);
        a.handle(Action::Dragon, &b);
        assert!(a.route.is_none());
        a.handle(Action::Pause, &b);
        a.advance(&b, 0.1);
        assert_eq!(a.game.enemies[0].frozen, frozen);
        a.handle(Action::Pause, &b);
        for _ in 0..18 {
            a.advance(&b, 0.1);
        }
        assert_eq!(a.game.enemies[0].distance, at);
        a.advance(&b, 0.2);
        assert!(a.game.enemies[0].distance > at);
        for _ in 0..240 {
            a.advance(&b, 0.1);
        }
        assert_eq!(a.game.phase, Phase::Ready);
        a.handle(Action::Start, &b);
        a.handle(Action::Dragon, &b);
        assert!(a.route.is_some() && !a.game.flight_used);
    }
    #[test]
    fn music_and_effects_are_saved_independently_of_stars() {
        let b = Book::load();
        let dir = std::env::temp_dir().join(format!("dornwacht-audio-{}", std::process::id()));
        let open = || App::new(&b, Some(dir.join("stars.json")));
        let mut a = open();
        a.handle(Action::Music, &b);
        assert!(open().sound && !open().music);
        a.handle(Action::Audio, &b);
        a.handle(Action::Music, &b);
        assert!(!open().sound && open().music);
        assert!(!dir.join("stars.json").exists());
        std::fs::remove_file(dir.join("audio.json")).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn window_icons_have_transparent_margins_and_an_opaque_center() {
        let icon = art::window_icon();
        for (size, rgba) in [
            (16, &icon.small[..]),
            (32, &icon.medium[..]),
            (64, &icon.big[..]),
        ] {
            assert_eq!(rgba[3], 0);
            assert_eq!(rgba[(size * size / 2 + size / 2) * 4 + 3], 255);
        }
    }
}
