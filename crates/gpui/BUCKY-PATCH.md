# Bucky: диагностическая копия gpui-fast 0.1.13

Только ветка `agent/gpui-fast-trial`. Копия из registry, подключена `[patch.crates-io]`. Добавлена трасса
`GPUI_FAST_TRACE=1` в stderr (`src/bucky_trace.rs`): notify/refresh с местом вызова, записи в сущности при отрисовке
(место — последний `Entity::update`), `global_mut` с местом, причина пометки вида грязным
(`fast/retained.rs::mark_changed_retained_views_dirty`). Без переменной окружения поведение не меняется. Лицензия
Apache-2.0 исходника сохранена. Подробности — `docs/dev-notes/2026-12-14-gpui-fast-trial.md`.
