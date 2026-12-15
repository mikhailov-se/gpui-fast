//! Bucky: при `GPUI_FAST_TRACE=1` печатает в stderr каждый `notify`, `refresh_windows`, `Window::refresh`
//! с местом вызова и метку кадра — чтобы видеть, что лишает кадр переиспользования видов. Без переменной — одна
//! проверка флага.
use std::sync::OnceLock;

fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("GPUI_FAST_TRACE").is_ok_and(|v| v == "1"))
}

pub fn event(kind: &str, what: &str, at: &std::panic::Location<'_>) {
    if enabled() {
        eprintln!("FASTTRACE {kind} {what} {}:{}", at.file(), at.line());
    }
}

pub fn frame() {
    if enabled() {
        eprintln!("FASTTRACE frame");
    }
}

pub fn start() -> Option<std::time::Instant> {
    enabled().then(std::time::Instant::now)
}

pub fn built(view: &str, started: Option<std::time::Instant>) {
    if let Some(started) = started {
        eprintln!("FASTTRACE build {view} {}", started.elapsed().as_micros());
    }
}

thread_local! {
    static NAMES: std::cell::RefCell<gpui_util::collections::FxHashMap<crate::EntityId, &'static str>> = Default::default();
}

/// Запомнить тип сущности по id (чтение и `update` знают тип).
pub(crate) fn name(entity: crate::EntityId, name: &'static str) {
    if enabled() {
        NAMES.with_borrow_mut(|names| {
            names.entry(entity).or_insert(name);
        });
    }
}

pub(crate) fn name_of(entity: crate::EntityId) -> &'static str {
    NAMES.with_borrow(|names| names.get(&entity).copied().unwrap_or("?"))
}

/// Запись в сущность во время отрисовки (такая запись грязнит виды, которые её читали).
pub(crate) fn written(entity: crate::EntityId) {
    if enabled() {
        let at = CALLER.get().map_or(String::from("?"), |at| format!("{}:{}", at.file(), at.line()));
        eprintln!("FASTTRACE written {} {at}", name_of(entity));
    }
}

thread_local! {
    static CALLER: std::cell::Cell<Option<&'static std::panic::Location<'static>>> = const { std::cell::Cell::new(None) };
}

/// Последний `Entity::update` — место вызова для следующей записи.
pub fn caller(at: &'static std::panic::Location<'static>) {
    if enabled() {
        CALLER.set(Some(at));
    }
}

/// Вид помечен грязным перед кадром: тип, путь (`view`/`cached`/`inside_notified`), изменилась ли прочитанная
/// позиция прокрутки (`offset`), какие прочитанные сущности уведомлены (`changed`) или записаны при отрисовке
/// (`written`), изменились ли глобалы/версии (`globals_or_states`).
pub(crate) fn dirty(
    _window: &crate::Window,
    cx: &crate::App,
    entity: crate::EntityId,
    path: &str,
    offset: bool,
    dependencies: &crate::fast::dependencies::RenderDependencies,
) {
    if !enabled() {
        return;
    }
    let (changed, written, globals, states) = cx.bucky_explain(dependencies);
    let globals: Vec<_> = globals.into_iter().map(global_name_of).collect();
    let changed: Vec<_> = changed.into_iter().map(name_of).collect();
    let written: Vec<_> = written.into_iter().map(name_of).collect();
    eprintln!(
        "FASTTRACE dirty {} {path} offset={offset} globals={globals:?} states={states} changed={changed:?} written={written:?}",
        name_of(entity)
    );
}

thread_local! {
    static GLOBALS: std::cell::RefCell<gpui_util::collections::FxHashMap<std::any::TypeId, &'static str>> = Default::default();
}

pub(crate) fn global_name(id: std::any::TypeId, name: &'static str) {
    if enabled() {
        GLOBALS.with_borrow_mut(|names| {
            names.entry(id).or_insert(name);
        });
    }
}

fn global_name_of(id: std::any::TypeId) -> &'static str {
    GLOBALS.with_borrow(|names| names.get(&id).copied().unwrap_or("?"))
}

/// `global_mut` (через него идут и `update_global`): тип и место вызова.
pub(crate) fn global_write(id: std::any::TypeId, name: &'static str, at: &std::panic::Location<'_>) {
    if enabled() {
        global_name(id, name);
        eprintln!("FASTTRACE global {name} {}:{}", at.file(), at.line());
    }
}

/// Решение слоя прокрутки: место, причина.
pub(crate) fn layer(what: std::fmt::Arguments<'_>) {
    if enabled() {
        eprintln!("FASTTRACE layer {what}");
    }
}

/// Чтение сущности (или смещения прокрутки) во время записи зависимостей вида — при `GPUI_FAST_TRACE_READ=<части
/// имени типа через запятую, `offset` — смещения прокрутки>`: показывает, какая строка подписала вид на сущность.
#[track_caller]
pub(crate) fn read(name: &str, at: &std::panic::Location<'_>) {
    static FILTER: OnceLock<Option<String>> = OnceLock::new();
    let filter = FILTER.get_or_init(|| std::env::var("GPUI_FAST_TRACE_READ").ok().filter(|f| !f.is_empty()));
    if let Some(filter) = filter
        && enabled()
        && filter.split(',').any(|part| name.contains(part))
    {
        eprintln!("FASTTRACE read {name} {}:{}", at.file(), at.line());
    }
}
