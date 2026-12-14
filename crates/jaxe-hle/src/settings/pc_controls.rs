  use super::{BACK, CONFIRM, DOWN, LEFT, NEXT_PAGE, PREV_PAGE, RIGHT, TOGGLE, UP};
use crate::modules::gameinput::mnk;
use jaxe_gpu::overlay::{self, Band, Panel, PointerHit, Row, Span, Tone};
use std::collections::VecDeque;
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

const COLUMNS: u16 = 76;
const VISIBLE: usize = 10;
const GROUPS: [&str; 5] = ["Déplacements", "Actions", "Véhicules", "Menus", "Souris"];
const GROUP_COLUMNS: [u16; 5] = [1, 18, 30, 45, 59];
const ACTIONS: &[(&str, &str, usize)] = &[
    ("MoveUp", "Avancer / accélérer", 0),
    ("MoveDown", "Reculer / freiner", 0),
    ("MoveLeft", "Aller / tourner à gauche", 0),
    ("MoveRight", "Aller / tourner à droite", 0),
    ("RT", "Tirer", 1),
    ("LT", "Viser", 1),
    ("A", "Sauter / confirmer", 1),
    ("B", "S’accroupir / retour", 1),
    ("X", "Recharger / mêlée", 1),
    ("Handbrake", "Frein à main", 2),
    ("Y", "Entrer / sortir du véhicule", 1),
    ("LB", "Roue des armes", 1),
    ("RB", "Se mettre à couvert", 1),
    ("LS", "Courir / klaxon", 1),
    ("RS", "Regarder derrière", 1),
    ("Camera", "Changer de caméra", 0),
    ("Focus", "Capacité spéciale", 1),
    ("Menu", "Pause", 3),
    ("View", "Carte", 3),
    ("DpadUp", "Téléphone / haut", 3),
    ("DpadDown", "Bas", 3),
    ("DpadLeft", "Radio / gauche", 3),
    ("DpadRight", "Interagir / droite", 3),
    ("RightStickMouse", "Souris vers stick droit", 0),
    ("DpadModifier", "Déplacement vers croix directionnelle", 0),
    ("LookUp", "Stick droit vers le haut", 0),
    ("LookDown", "Stick droit vers le bas", 0),
    ("LookLeft", "Stick droit vers la gauche", 0),
    ("LookRight", "Stick droit vers la droite", 0),
    ("VehicleLeanUp", "Incliner le véhicule vers l’avant", 2),
    ("VehicleLeanDown", "Incliner le véhicule vers l’arrière", 2),
    ("AircraftThrottle", "Accélérer en avion", 2),
    ("AircraftBrake", "Freiner en avion", 2),
];

static OPEN: AtomicBool = AtomicBool::new(false);
static ACCESS: AtomicBool = AtomicBool::new(false);
static POINTER: Mutex<VecDeque<PointerAction>> = Mutex::new(VecDeque::new());
static STATE: Mutex<Option<Editor>> = Mutex::new(None);
static CLAIMED_CLICK: AtomicBool = AtomicBool::new(false);

pub(crate) fn window_message(
    hwnd: windows_sys::Win32::Foundation::HWND,
    message: u32,
    _wparam: usize,
    lparam: isize,
) -> bool {
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;
    let left = message == wm::WM_LBUTTONDOWN || message == wm::WM_LBUTTONDBLCLK;
    if message == wm::WM_LBUTTONUP && CLAIMED_CLICK.swap(false, Ordering::AcqRel) {
        return true;
    }
    if is_open()
        && matches!(
            message,
            wm::WM_LBUTTONUP
                | wm::WM_RBUTTONDOWN
                | wm::WM_RBUTTONUP
                | wm::WM_MBUTTONDOWN
                | wm::WM_MBUTTONUP
                | wm::WM_XBUTTONDOWN
                | wm::WM_XBUTTONUP
                | wm::WM_MOUSEMOVE
        )
    {
        return true;
    }
    if !left && message != wm::WM_MOUSEWHEEL {
        return false;
    }
    let mut rect = windows_sys::Win32::Foundation::RECT::default();
    if unsafe { wm::GetClientRect(hwnd, &mut rect) } == 0 || rect.right <= 0 || rect.bottom <= 0 {
        return false;
    }
    let (x, y) = if message == wm::WM_MOUSEWHEEL {
        let mut point = windows_sys::Win32::Foundation::POINT::default();
        if unsafe { wm::GetCursorPos(&mut point) } == 0
            || unsafe { windows_sys::Win32::Graphics::Gdi::ScreenToClient(hwnd, &mut point) } == 0
        {
            return is_open();
        }
        (point.x, point.y)
    } else {
        (
            lparam as u16 as i16 as i32,
            (lparam >> 16) as u16 as i16 as i32,
        )
    };
    let wheel = if message == wm::WM_MOUSEWHEEL {
        ((_wparam >> 16) as u16 as i16).into()
    } else {
        0
    };
    let consumed = pointer(
        x as f32 / rect.right as f32,
        y as f32 / rect.bottom as f32,
        left,
        wheel,
    );
    if consumed && left {
        CLAIMED_CLICK.store(true, Ordering::Release)
    }
    consumed
}

#[derive(Clone, Copy)]
enum PointerAction {
    Open,
    Click(PointerHit),
    Scroll(i32),
}
#[derive(Clone, Copy)]
struct Capture {
    action: usize,
    append: bool,
    armed: bool,
}
#[derive(Default)]
struct Editor {
    open: bool,
    group: usize,
    selected: usize,
    top: usize,
    held: u32,
    capture: Option<Capture>,
    swallow: bool,
    note: String,
    repeat: Option<(u32, Instant)>,
}

fn span(column: u16, text: impl Into<String>, tone: Tone) -> Span {
    Span {
        column,
        text: text.into(),
        tone,
    }
}
fn row(band: Band, spans: Vec<Span>) -> Row {
    Row { band, spans }
}
fn short(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut out: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() {
        out.pop();
        out.push('…');
    }
    out
}
fn actions(group: usize) -> Vec<usize> {
    ACTIONS
        .iter()
        .enumerate()
        .filter(|(_, action)| action.2 == group)
        .map(|(i, _)| i)
        .collect()
}
fn key_name(vk: u8) -> String {
    match vk {
        1 => "Clic gauche".into(),
        2 => "Clic droit".into(),
        4 => "Clic molette".into(),
        5 => "Souris 4".into(),
        6 => "Souris 5".into(),
        mnk::WHEEL_UP => "Molette ↑".into(),
        mnk::WHEEL_DOWN => "Molette ↓".into(),
        b'A'..=b'Z' => char::from(mnk::printed_letters()[(vk - b'A') as usize]).to_string(),
        _ => mnk::vk_name(vk),
    }
}
fn binding_text(bindings: &mnk::Bindings, key: &str) -> String {
    let keys = bindings.keys_for(key);
    if keys.is_empty() {
        "Non assigné".into()
    } else {
        keys.into_iter()
            .map(key_name)
            .collect::<Vec<_>>()
            .join(" / ")
    }
}

pub(super) fn is_open() -> bool {
    OPEN.load(Ordering::Acquire)
}

  pub(super) fn pointer(nx: f32, ny: f32, button_down: bool, wheel: i32) -> bool {
    let action = if is_open() {
        if mnk::capturing_rebind() {
            return true;
        }
        if wheel != 0 {
            Some(PointerAction::Scroll(wheel))
        } else if button_down {
            overlay::pointer_hit(false, nx, ny).map(PointerAction::Click)
        } else {
            None
        }
    } else if ACCESS.load(Ordering::Acquire)
        && button_down
        && overlay::pointer_hit(true, nx, ny).is_some()
    {
        Some(PointerAction::Open)
    } else {
        None
    };
    if let Some(action) = action {
        let mut queue = POINTER.lock().unwrap_or_else(|e| e.into_inner());
        if queue.len() < 32 {
            queue.push_back(action)
        };
        return true;
    }
    is_open()
}

fn access_panel() -> Panel {
    Panel {
        columns: 33,
        rows: vec![
            row(
                Band::Title,
                vec![span(1, "PARAMÈTRES PC · ValProject", Tone::Heading)],
            ),
            row(
                Band::Selected,
                vec![span(1, "CLAVIER / SOURIS", Tone::Value)],
            ),
            row(
                Band::Plain,
                vec![span(1, "Cliquer pour configurer", Tone::Dim)],
            ),
        ],
    }
}

impl Editor {
    fn count(&self) -> usize {
        if self.group == 4 {
            6
        } else {
            actions(self.group).len()
        }
    }
    fn opened(&mut self, held: u32) {
        self.open = true;
        self.capture = None;
        self.swallow = true;
        self.held = held;
        self.note = "Choisis une action puis appuie sur la touche souhaitée.".into();
        OPEN.store(true, Ordering::Release);
        ACCESS.store(false, Ordering::Release);
        super::set_menu_open(true);
        overlay::hide_pause_access();
        self.show();
        tracing::info!("pc_controls: editor opened from pause/settings");
    }
    fn close(&mut self) {
        self.open = false;
        self.capture = None;
        self.swallow = true;
        self.held = 0;
        self.repeat = None;
        mnk::set_capturing_rebind(false);
        OPEN.store(false, Ordering::Release);
        super::set_menu_open(false);
        overlay::hide();
        tracing::info!("pc_controls: editor closed, returning to the native menu");
    }
    fn category(&mut self, group: usize) {
        self.group = group % GROUPS.len();
        self.selected = 0;
        self.top = 0;
        self.note.clear();
        self.show()
    }
    fn keep_visible(&mut self) {
        self.selected = self.selected.min(self.count().saturating_sub(1));
        if self.selected < self.top {
            self.top = self.selected
        } else if self.selected >= self.top + VISIBLE {
            self.top = self.selected + 1 - VISIBLE
        }
    }
    fn capture(&mut self, append: bool) {
        if self.group == 4 {
            self.option(1);
            return;
        }
        if let Some(action) = actions(self.group).get(self.selected).copied() {
            self.capture = Some(Capture {
                action,
                append,
                armed: false,
            });
            self.note = "Relâche le clic, puis presse une touche, un bouton ou la molette.".into();
            mnk::set_capturing_rebind(true);
            let _ = mnk::take_rebind_mouse_vk();
            self.show();
        }
    }
    fn edit(&mut self, action: usize, key: Option<u8>, append: bool, defaults: bool) {
        let name = ACTIONS[action].0;
        let result = mnk::update(|bindings| {
            let mut keys = if defaults {
                mnk::Bindings::default().keys_for(name)
            } else if append {
                bindings.keys_for(name)
            } else {
                vec![]
            };
            if let Some(key) = key {
                if !keys.contains(&key) {
                    keys.push(key)
                }
            }
            bindings.set_keys_for(name, keys);
        });
        self.note = match result {
            Ok(_) => {
                tracing::info!(
                    action = name,
                    "pc_controls: binding committed to disk and live input"
                );
                "Touches appliquées et enregistrées.".into()
            }
            Err(e) => format!("Échec de l’enregistrement : {e}"),
        };
    }
    fn option(&mut self, direction: i32) {
        let selected = self.selected;
        let result = mnk::update(|b| match selected {
            0 => b.enabled = !b.enabled,
            1 => {
                b.mouse_sensitivity = (b.mouse_sensitivity + direction as f32 * 0.0001)
                    .clamp(mnk::MIN_NATIVE_SENS, mnk::MAX_NATIVE_SENS)
            }
            2 => b.invert_y = !b.invert_y,
            3 => b.menu_mouse = !b.menu_mouse,
            4 => {
                b.vehicle_auto_center = mnk::AutoCenterMode::from_index(
                    (b.vehicle_auto_center.to_index() as i32 + direction).rem_euclid(3) as usize,
                )
            }
            5 => {
                b.prompts = mnk::PromptMode::from_index(
                    (b.prompts.to_index() as i32 + direction).rem_euclid(3) as usize,
                )
            }
            _ => {}
        });
        if result.is_ok() {
            crate::mousehook::sync_vehicle_auto_center_from_env()
        }
        self.note = match result {
            Ok(_) => {
                if selected == 5 {
                    "Icônes enregistrées ; certaines images déjà chargées nécessitent un redémarrage.".into()
                } else {
                    "Réglage appliqué et enregistré.".into()
                }
            }
            Err(e) => format!("Échec de l’enregistrement : {e}"),
        };
    }
    fn click(&mut self, hit: PointerHit) {
        if hit.row == 0 && hit.column >= 65.0 {
            self.close();
            return;
        }
        if hit.row == 1 {
            if let Some(group) = GROUP_COLUMNS
                .iter()
                .rposition(|&column| hit.column >= f32::from(column))
            {
                self.category(group)
            }
            return;
        }
        if (4..4 + VISIBLE).contains(&hit.row) {
            let index = self.top + hit.row - 4;
            if index >= self.count() {
                return;
            }
            self.selected = index;
            if self.group == 4 {
                self.option(if hit.column < 49.0 { -1 } else { 1 })
            } else if let Some(action) = actions(self.group).get(index).copied() {
                if hit.column >= 70.0 {
                    self.edit(action, None, false, true)
                } else if hit.column >= 65.0 {
                    self.edit(action, None, false, false)
                } else {
                    self.capture(hit.column >= 60.0)
                }
            }
            self.show();
        }
    }
    fn show(&self) {
        overlay::show(self.panel())
    }
    fn panel(&self) -> Panel {
        let bindings = mnk::current();
        let list = actions(self.group);
        let tabs = GROUPS
            .iter()
            .enumerate()
            .map(|(i, text)| {
                span(
                    GROUP_COLUMNS[i],
                    if i == self.group {
                        format!("[{text}]")
                    } else {
                        text.to_string()
                    },
                    if i == self.group {
                        Tone::Value
                    } else {
                        Tone::Dim
                    },
                )
            })
            .collect();
        let mut rows = vec![
            row(
                Band::Title,
                vec![
                    span(1, "GTA VI · PARAMÈTRES CLAVIER / SOURIS", Tone::Heading),
                    span(66, "[Fermer]", Tone::Dim),
                ],
            ),
            row(Band::Plain, tabs),
            row(Band::Rule, vec![]),
            row(
                Band::Plain,
                vec![
                    span(1, "ACTION", Tone::Dim),
                    span(34, "TOUCHE(S)", Tone::Dim),
                    span(60, "AJOUT", Tone::Dim),
                    span(66, "X", Tone::Dim),
                    span(70, "DÉF.", Tone::Dim),
                ],
            ),
        ];
        for slot in 0..VISIBLE {
            let index = self.top + slot;
            let selected = index == self.selected;
            let (label, value) = if self.group == 4 {
                let on = |value| {
                    if value {
                        "Activé".to_string()
                    } else {
                        "Désactivé".to_string()
                    }
                };
                match index {
                    0 => ("Clavier et souris", on(bindings.enabled)),
                    1 => (
                        "Sensibilité souris",
                        format!("{:.4}", bindings.mouse_sensitivity),
                    ),
                    2 => ("Inverser l’axe vertical", on(bindings.invert_y)),
                    3 => ("Souris dans les menus", on(bindings.menu_mouse)),
                    4 => (
                        "Recentrage en véhicule",
                        bindings.vehicle_auto_center.display_label().into(),
                    ),
                    5 => ("Icônes des commandes", bindings.prompts.as_str().into()),
                    _ => ("", String::new()),
                }
            } else if let Some(&action) = list.get(index) {
                (
                    ACTIONS[action].1,
                    binding_text(&bindings, ACTIONS[action].0),
                )
            } else {
                ("", String::new())
            };
            let value = if selected && self.capture.is_some() {
                "Presse une touche…".into()
            } else {
                short(&value, 24)
            };
            let mut spans = vec![
                span(
                    1,
                    short(label, 31),
                    if selected { Tone::Heading } else { Tone::Text },
                ),
                span(34, value, Tone::Value),
            ];
            if !label.is_empty() {
                if self.group != 4 {
                    spans.extend([
                        span(61, "[+]", Tone::Now),
                        span(66, "[X]", Tone::Later),
                        span(71, "[↺]", Tone::Dim),
                    ])
                } else {
                    spans.push(span(61, "[-]  [+]", Tone::Now))
                }
            }
            rows.push(row(
                if selected {
                    Band::Selected
                } else {
                    Band::Plain
                },
                spans,
            ));
        }
        rows.extend([
            row(Band::Rule, vec![]),
            row(Band::Plain, vec![span(1, short(&self.note, 73), Tone::Now)]),
            row(
                Band::Plain,
                vec![span(
                    1,
                    "Clic : remplacer · [+] ajouter · [X] effacer · [↺] défaut",
                    Tone::Dim,
                )],
            ),
            row(
                Band::Plain,
                vec![span(
                    1,
                    if self.capture.is_some() {
                        "Échap : annuler · Suppr : désassigner · F10 réservé au menu"
                    } else {
                        "Tab : catégorie · ↑/↓ : action · Entrée : modifier · Échap : retour"
                    },
                    Tone::Dim,
                )],
            ),
            row(
                Band::Plain,
                vec![span(
                    1,
                    "ValProject · by Squirr · changements enregistrés automatiquement",
                    Tone::Dim,
                )],
            ),
        ]);
        Panel {
            columns: COLUMNS,
            rows,
        }
    }
}

 pub(super) fn input(held: u32, anything: bool, raw_keys: &[u8]) -> bool {
    let events: Vec<_> = POINTER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .drain(..)
        .collect();
    let mut state = STATE.lock().unwrap_or_else(|e| e.into_inner());
    let editor = state.get_or_insert_with(Editor::default);
    if !editor.open && !super::menu::is_open() {
        let visible = crate::mousehook::native_pause_visible();
        if ACCESS.swap(visible, Ordering::AcqRel) != visible {
            tracing::info!(visible, "pc_controls: pause/settings access visibility");
            if visible {
                overlay::show_pause_access(access_panel())
            } else {
                overlay::hide_pause_access()
            }
        }
    } else if ACCESS.swap(false, Ordering::AcqRel) {
        overlay::hide_pause_access()
    }
    let any = anything || mnk::mouse_buttons_held();
    for event in events {
        match event {
            PointerAction::Open
                if !super::menu::is_open() && crate::mousehook::native_pause_visible() =>
            {
                editor.opened(held)
            }
            PointerAction::Click(hit) if editor.open && editor.capture.is_none() => {
                editor.click(hit)
            }
            PointerAction::Scroll(delta) if editor.open && editor.capture.is_none() => {
                if delta < 0 {
                    editor.selected = (editor.selected + 1).min(editor.count().saturating_sub(1))
                } else {
                    editor.selected = editor.selected.saturating_sub(1)
                }
                editor.keep_visible();
                editor.show()
            }
            _ => {}
        }
    }
    if editor.swallow {
        let _ = mnk::take_rebind_mouse_vk();
        if !any {
            editor.swallow = false;
            editor.held = 0
        }
        return true;
    }
    if !editor.open {
        return false;
    }
    if let Some(mut capture) = editor.capture {
        if !capture.armed {
            let _ = mnk::take_rebind_mouse_vk();
            if !any {
                capture.armed = true;
                editor.capture = Some(capture)
            }
            return true;
        }
        let mouse = mnk::take_rebind_mouse_vk();
        let key = mouse.or_else(|| {
            raw_keys
                .iter()
                .copied()
                .find(|vk| *vk != 0x79)
                .map(mnk::physical_binding_vk)
        });
        if let Some(key) = key {
            if key == 0x1B {
                editor.note = "Modification annulée.".into()
            } else if ACTIONS[capture.action].0 == "DpadModifier"
                && (matches!(key, 1..=6 | mnk::WHEEL_UP | mnk::WHEEL_DOWN))
            {
                editor.note = "Cette commande attend une touche du clavier.".into()
            } else {
                editor.edit(
                    capture.action,
                    if key == 0x2E {
                        None
                    } else {
                        Some(mnk::normalize_rebind_vk(key))
                    },
                    capture.append && key != 0x2E,
                    false,
                )
            }
            editor.capture = None;
            mnk::set_capturing_rebind(false);
            editor.swallow = true;
            editor.show();
        }
        return true;
    }
    let mut pressed = held & !editor.held;
    editor.held = held;
    let directions = UP | DOWN;
    let now = Instant::now();
    if pressed & directions != 0 {
        let direction = pressed & directions;
        editor.repeat = Some((direction, now + Duration::from_millis(350)))
    } else if let Some((direction, at)) = editor.repeat {
        if held & direction == 0 {
            editor.repeat = None
        } else if now >= at {
            pressed |= direction;
            editor.repeat = Some((direction, now + Duration::from_millis(90)))
        }
    }
    if pressed & (BACK | TOGGLE) != 0 {
        editor.close();
        return true;
    }
    if pressed & (NEXT_PAGE | PREV_PAGE) != 0 {
        editor.category(
            (editor.group
                + if pressed & NEXT_PAGE != 0 {
                    1
                } else {
                    GROUPS.len() - 1
                })
                % GROUPS.len(),
        )
    } else if pressed & UP != 0 {
        editor.selected = editor.selected.saturating_sub(1);
        editor.keep_visible();
        editor.show()
    } else if pressed & DOWN != 0 {
        editor.selected = (editor.selected + 1).min(editor.count().saturating_sub(1));
        editor.keep_visible();
        editor.show()
    } else if pressed & CONFIRM != 0 {
        editor.capture(false)
    } else if editor.group == 4 && pressed & (LEFT | RIGHT) != 0 {
        editor.option(if pressed & LEFT != 0 { -1 } else { 1 });
        editor.show()
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::UI::WindowsAndMessaging as wm;

    #[test]
    fn editor_records_real_bindings_and_preserves_input_until_release() {
        if std::env::var("VALPROJECT_PC_CONTROL_TEST_CHILD").as_deref() != Ok("1") {
            let temporary = std::env::temp_dir().join(format!(
                "ValProject-PC-controls-test-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            std::fs::create_dir_all(&temporary).unwrap();
            let result=std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact","settings::pc_controls::tests::editor_records_real_bindings_and_preserves_input_until_release","--nocapture","--test-threads=1"])
                .env("VALPROJECT_PC_CONTROL_TEST_CHILD","1").env("JAXE_MNK_BINDINGS",temporary.join("bindings.ini")).output().unwrap();
            let success = result.status.success();
            let output = format!(
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            assert!(temporary.is_absolute() && temporary.starts_with(std::env::temp_dir()));
            std::fs::remove_dir_all(&temporary).unwrap();
            assert!(success, "{output}");
            println!("{output}");
            return;
        }
        let path = mnk::bindings_path();
        assert!(
            path.parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("ValProject-PC-controls-test-")
        );
        let before = mnk::current();
        let before = (*before).clone();
        assert_eq!(ACTIONS.len(), mnk::CONTROLS.len());
        for action in ACTIONS {
            assert!(mnk::CONTROLS.iter().any(|control| control.key == action.0));
        }
        {
            let mut guard = STATE.lock().unwrap();
            *guard = Some(Editor::default());
            guard.as_mut().unwrap().opened(0);
        }
        assert!(input(0, false, &[]));  
        assert!(input(CONFIRM, true, &[13]));
        assert!(input(CONFIRM, true, &[13]));
        assert_eq!(mnk::current().keys_for("MoveUp"), before.keys_for("MoveUp"));
        input(0, false, &[]);
        input(0, true, &[b'T']);
        assert_eq!(mnk::current().keys_for("MoveUp"), vec![b'T']);
        assert!(input(0, true, &[b'T']));
        assert!(input(0, false, &[]));
        mnk::note_button(wm::WM_LBUTTONDOWN, 0);
        POINTER
            .lock()
            .unwrap()
            .push_back(PointerAction::Click(PointerHit {
                row: 4,
                column: 61.0,
            }));
        input(0, false, &[]);
        assert_eq!(mnk::current().keys_for("MoveUp"), vec![b'T']);
        mnk::note_button(wm::WM_LBUTTONUP, 0);
        input(0, false, &[]);
        input(0, true, &[b'R']);
        input(0, false, &[]);
        assert_eq!(mnk::current().keys_for("MoveUp"), vec![b'T', b'R']);
        for control in mnk::CONTROLS
            .iter()
            .filter(|control| control.key != "MoveUp")
        {
            assert_eq!(
                mnk::current().keys_for(control.key),
                before.keys_for(control.key)
            );
        }
        let saved = std::fs::read(&path).unwrap();
        input(CONFIRM, true, &[13]);
        input(0, false, &[]);
        input(BACK, true, &[27]);
        input(0, false, &[]);
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        {
            STATE.lock().unwrap().as_mut().unwrap().category(1);
        }
        input(CONFIRM, true, &[13]);
        input(0, false, &[]);
        mnk::note_button(wm::WM_RBUTTONDOWN, 0);
        input(0, false, &[]);
        assert_eq!(mnk::current().keys_for("RT"), vec![2]);
        mnk::note_button(wm::WM_RBUTTONUP, 0);
        input(0, false, &[]);
        input(CONFIRM, true, &[13]);
        input(0, false, &[]);
        mnk::wheel_scroll(std::ptr::null_mut(), 120);
        input(0, false, &[]);
        input(0, false, &[]);
        assert_eq!(mnk::current().keys_for("RT"), vec![mnk::WHEEL_UP]);
        input(CONFIRM, true, &[13]);
        input(0, false, &[]);
        input(0, true, &[46]);
        input(0, false, &[]);
        assert!(mnk::current().keys_for("RT").is_empty());
        POINTER
            .lock()
            .unwrap()
            .push_back(PointerAction::Click(PointerHit {
                row: 4,
                column: 72.0,
            }));
        input(0, false, &[]);
        assert_eq!(mnk::current().keys_for("RT"), before.keys_for("RT"));
        assert_eq!(mnk::current().keys_for("MoveUp"), vec![b'T', b'R']);
        let saved = std::fs::read(&path).unwrap();
        use std::os::windows::fs::OpenOptionsExt;
        let locked = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        assert!(
            mnk::update(|b| {
                b.set_keys_for("MoveUp", vec![b'U']);
            })
            .is_err()
        );
        assert_eq!(mnk::current().keys_for("MoveUp"), vec![b'T', b'R']);
        drop(locked);
        assert_eq!(std::fs::read(&path).unwrap(), saved);
        assert_eq!(
            std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
            1
        );
        assert!(input(BACK, true, &[27]));
        assert!(!is_open());
        assert!(input(BACK, true, &[27]));
        assert!(input(0, false, &[]));
        assert!(!input(0, false, &[]));
        assert!(path.is_file());
        println!(
            "PASS: 33 actions, click-release capture, keyboard, mouse, wheel, additional key, cancellation, single-action clear/default, atomic persistence/locked-file failure and close release barrier."
        );
    }
}
