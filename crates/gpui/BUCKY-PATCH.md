# Bucky: правки gpui-fast 0.1.23

Копия 0.1.23 из registry, подключена `[patch.crates-io]`; те же правки — в форке `mikhailov-se/gpui-fast`, ветка
`bucky/fast-0.1.23` (поверх тега `v0.1.23`; прежние, на 0.1.13, — `bucky/fast-0.1.13`). Добавлена трасса
`GPUI_FAST_TRACE=1` в stderr (`src/bucky_trace.rs`): notify/refresh с местом вызова, записи в сущности при отрисовке
(место — последний `Entity::update`), `global_mut` с местом, причина пометки вида грязным
(`fast/retained.rs::mark_changed_retained_views_dirty`). Без переменной окружения поведение не меняется. Лицензия
Apache-2.0 исходника сохранена. Подробности — `docs/dev-notes/2026-12-14-gpui-fast-trial.md`.

## Сшивка: причины отказа в трассе (15.12)

`fast/splice.rs::splice_layout`: каждый отказ пишет `FASTTRACE layer splice none #N <вид>` (номер — условие по
порядку; `#3` с разбором собственных чтений, `#8` со списком отложенных отрисовок), удача — `splice ok`.

## Сшивка кешируемого вида — в upstream (16.12)

Своя сшивка кешируемых видов (на 0.1.13) не переносилась: в 0.1.23 то же делает upstream —
`Window::splice_cached` (#117, «draw a cached view around its notified cached children»).

## Перерисовка вида без изменения сущности; места чтений в трассе (15.12)

- `Context::notify_redraw` (`fast/dependencies.rs::notify_redraw`, `App::invalidate_windows_of` — хвост `App::notify`):
  вид сущности рисуется заново, как от `notify`, но читатели сущности не считают её изменённой. Для состояния, которое
  рисует только этот вид, — смещения прокрутки в `ScrollHandle`: читатели смещения следуют за версией ручки. Новый
  публичный API — отступление от правил upstream, нужен Kit (`InputBaseState::update_scroll_offset`).
- `GPUI_FAST_TRACE_READ=<части имени типа через запятую, offset>` (вместе с `GPUI_FAST_TRACE=1`): каждое чтение
  такой сущности (`Entity::read`, `EntityMap::read` — `#[track_caller]`) или смещения (`ScrollHandle::offset`,
  `max_offset`, `note_offset_read`) во время записи зависимостей вида печатается с местом вызова:
  `FASTTRACE read <тип> <файл>:<строка>`.

## Сшивка: собственные зависимости и записи дыр; `Entity::query` (15.12)

- `fast/splice.rs::splice_prepaint`: у сшитого вида собственные зависимости (`own_dependencies`), как и общие, —
  `written_up_to(writes_now)`: их проверили перед сшивкой. Раньше они оставались с окном записей кадра, в котором вид
  строился, и запись, сделанная после, считалась чужой — вид перестраивался через кадр. Записи, сделанные дырами
  (перестроенными вложенными видами) в prepaint и в `splice_paint`, засчитываются виду как свои (`with_own_writes`),
  как при сборке вида целиком: вложенный ввод, пишущий своё состояние при отрисовке, не делает изменённым вид вокруг,
  который это состояние читает.
- `Entity::query` — публичная обёртка `fast::dependencies::query`: вид, рисующий часть другого вида его методами (с его
  обработчиками), обращается к нему без «изменения» для читателей. Новый публичный API — отступление от правил upstream.

## Прямые правки сущностей в тестах видны в окне (15.12)

- `TestAppContext::update_entity` (через него — `VisualTestContext`, `Entity::update` в тестах) после правки вызывает
  `App::note_changed_by_test`: сущность считается изменённой для читателей (`note_notify`), окна, которые её рисуют,
  помечаются к отрисовке (`WindowInvalidator::invalidate_view_quietly`). Наблюдатели (`observe`) не вызываются — как и
  без `notify` в upstream. Upstream при любой отрисовке строит всё окно заново и правку теста видит; Fast перестраивает
  только виды, чьи сущности изменились для них, и без этого правка теста в окне не появлялась. Только под
  `test`/`test-support`.

## Кадры анимаций и `painted_quads` в тестах; клик у последнего глифа (15.12)

- `Window::request_animation_frame` в окне тестовой платформы (`test_window`, только под `test`/`test-support`) не
  ставит `on_next_frame` с `notify`, а запоминает вид (`test_animation_views`): следующая отрисовка теста строит его
  заново (`invalidate_view_quietly`), окно грязным не становится — бесконечная анимация не рисуется без конца. Upstream
  строит окно целиком при каждой отрисовке и показывает ход анимации и так; без правки Fast оставлял уведомление в
  промежуточной точке анимации появления, и щелчок по его кнопке промахивался.
- `Window::painted_quads` (`fast::layers::scene::painted_quads`) отдаёт и прямоугольники групп скруглённой обрезки
  (`fast::rounded_clip_scene`, рекурсивно), и содержимое слоёв прокрутки — в координатах окна, с обрезкой по видимой
  области слоя. Upstream кладёт всё это в `scene.quads`.
- `LineLayout::closest_index_for_x`: у последнего глифа справа нет соседа — выбор между его началом и концом строки
  по ширине (перенос правки `vendor/gpui-pre` 306ab279a); иначе щелчок в левую половину последней клетки ставил
  курсор после неё.

## Тестовые API из патчей gpui-pre: доступность, цвета глифов, контуры (15.12, 16.12)

- `TestWindow::a11y_tree_update` сохраняет последнее обновление дерева, `VisualTestContext::accessibility_tree_update`
  его отдаёт (как `vendor/gpui-pre` 13f4ac946). `simulate_accessibility_activation` в 0.1.23 есть в upstream.
- `Window::capture_glyph_colors`: перерисовывает окно целиком и собирает цвета глифов внутри границ. Цвет снимается в
  обоих путях отрисовки глифа: `paint_glyph_with_state` и `paint_glyph_in_run` (`fast::glyphs`).
- `Window::painted_paths` (`fast::layers::scene::painted_paths`): контуры сцены вместе с группами скруглённой обрезки и
  слоями прокрутки, как `painted_quads`. В 0.1.23 контур сцены — `PaintedPath` из плиток, поэтому тесты получают
  `PaintedPathSample` (`bounds` — закрашиваемые пиксели, `content_mask`, `color`).
- `Path::bounds` и `Path::contains` (тестовые): готовый `Path` в 0.1.23 непрозрачен, а тесты полос строк Kit читали
  его границы и треугольники.

## Окно открывается сразу (16.12)

В 0.1.23 `App::open_window` возвращает задачу (zed#66285). Bucky открывает окна синхронно в сотнях мест (диалоги,
дочерние окна, тесты), поэтому `App::open_window` и `AsyncApp::open_window` снова открывают окно сразу и возвращают
`Result`, как в 0.1.13; асинхронный вариант upstream — `App::open_window_async`.
