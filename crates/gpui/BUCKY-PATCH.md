# Bucky: диагностическая копия gpui-fast 0.1.13

Только ветка `agent/gpui-fast-trial`. Копия из registry, подключена `[patch.crates-io]`. Добавлена трасса
`GPUI_FAST_TRACE=1` в stderr (`src/bucky_trace.rs`): notify/refresh с местом вызова, записи в сущности при отрисовке
(место — последний `Entity::update`), `global_mut` с местом, причина пометки вида грязным
(`fast/retained.rs::mark_changed_retained_views_dirty`). Без переменной окружения поведение не меняется. Лицензия
Apache-2.0 исходника сохранена. Подробности — `docs/dev-notes/2026-12-14-gpui-fast-trial.md`.

## Сшивка: причины отказа в трассе (15.12)

`fast/splice.rs::splice_layout`: каждый отказ пишет `FASTTRACE layer splice none #N <вид>` (номер — условие по
порядку; `#3` с разбором собственных чтений, `#8` со списком отложенных отрисовок), удача — `splice ok`.

## Сшивка кешируемого вида (15.12)

Кешируемый вид (`Entity::cached`/`AnyView::cached`), грязный только из-за вложенного, раньше строился заново целиком;
теперь дорисовывается из прошлого кадра вокруг перестроенных вложенных видов, как обычный вид.

- `fast/retained.rs`: у записи `RetainedSubtree::cached_root` — узел, в котором содержимое кешируемого вида
  раскладывается как отдельный корень при его prepaint. Ветка `ViewLayout::Cached` в prepaint сначала пробует
  `Window::splice_cached`, затем строит вид как раньше.
- `fast/splice.rs::splice_cached`: условия как у `splice_layout`, но собственные чтения проверяются по правилу
  кешируемого вида (`notified_dependencies_changed`: запись без `notify` не в счёт) и место — по
  `retained_context_matches`. Узлы вида — то, что занял его prepaint, кроме узлов дыр (их раскладки и их prepaint).
  Дыры раскладываются заново на своих узлах; если какая-то раскладка изменилась — корень содержимого считается
  заново, и собственные узлы вида должны выйти теми же. Иначе — отказ (`splice cached none <причина>`), дыры
  переходят к перестраиваемому виду (`stash_gaps`).
- `Splice::cached_kept`: `splice_prepaint` берёт ключи кешируемого вида из него и добавляет к ним узлы, которые дыры
  заняли раскладкой в этом кадре.

## Перерисовка вида без изменения сущности; места чтений в трассе (15.12)

- `Context::notify_redraw` (`fast/dependencies.rs::notify_redraw`, `App::invalidate_windows_of` — хвост `App::notify`):
  вид сущности рисуется заново, как от `notify`, но читатели сущности не считают её изменённой. Для состояния, которое
  рисует только этот вид, — смещения прокрутки в `ScrollHandle`: читатели смещения следуют за версией ручки. Новый
  публичный API — отступление от правил upstream, нужен Kit (`InputBaseState::update_scroll_offset`).
- `GPUI_FAST_TRACE_READ=<части имени типа через запятую, offset>` (вместе с `GPUI_FAST_TRACE=1`): каждое чтение
  такой сущности (`Entity::read`, `EntityMap::read` — `#[track_caller]`) или смещения (`ScrollHandle::offset`,
  `max_offset`, `note_offset_read`) во время записи зависимостей вида печатается с местом вызова:
  `FASTTRACE read <тип> <файл>:<строка>`.
