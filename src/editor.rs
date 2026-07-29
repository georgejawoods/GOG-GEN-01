use std::sync::Arc;
use nih_plug::prelude::*;
use nih_plug_egui::{create_egui_editor, egui, EguiState};

use crate::{GogGen01Params, Waveform};

pub fn create(params: Arc<GogGen01Params>, editor_state: Arc<EguiState>) -> Option<Box<dyn Editor>> {
    create_egui_editor(
        editor_state,
        params.clone(),
        |_, _| {},
        move |ctx, setter, _state| {
            // МОНОХРОМНАЯ ТЕМА
            let mut visuals = egui::Visuals::dark();
            visuals.window_fill = egui::Color32::from_rgb(17, 17, 17);
            visuals.panel_fill = egui::Color32::from_rgb(17, 17, 17);

            visuals.selection.bg_fill = egui::Color32::from_rgb(255, 0, 51);
            visuals.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);

            visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);

            visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
            visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);

            ctx.set_visuals(visuals);
            // 1. ЛЕВАЯ СТОЙКА: Выбор формы волны (160px)
            egui::SidePanel::left("wave_panel")
                .exact_width(160.0)
                .frame(
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(17, 17, 17))
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(40, 40, 40)))
                        .inner_margin(12.0),
                )
                .show(ctx, |ui| {
                    ui.label(
                        egui::RichText::new("01 // WAVEFORM")
                            .monospace()
                            .strong()
                            .size(11.0)
                            .color(egui::Color32::from_rgb(200, 200, 200)),
                    );
                    ui.add_space(15.0);

                    // Список твоих трех доступных волн
                    let variants = [
                        (Waveform::Sine,       "[  SIN  ]"),
                        (Waveform::Triangle,   "[  TRI  ]"),
                        (Waveform::Sawtooth,   "[  SAW  ]"),
                        (Waveform::Square,     "[  SQR  ]"),
                        (Waveform::WhiteNoise, "[ NOISE ]"),
                        (Waveform::Impulse,    "[  IMP  ]"),
                    ];

                    for (variant, label_text) in variants {
                        let is_selected = params.waveform.value() == variant;

                        // Если кнопка активна — красим в фирменный акцентный #FF0033
                        let text = egui::RichText::new(label_text).monospace();

                        // Растягиваем кнопку на всю ширину левой панели (136px с учетом отступов)
                        if ui
                            .add_sized(
                                [ui.available_width(), 28.0],
                                egui::SelectableLabel::new(is_selected, text),
                            )
                            .clicked()
                        {
                            setter.begin_set_parameter(&params.waveform);
                            setter.set_parameter(&params.waveform, variant);
                            setter.end_set_parameter(&params.waveform);
                        }
                        ui.add_space(4.0);
                    }
                });

            // 2. НИЖНЯЯ ПАНЕЛЬ С ПАРАМЕТРАМИ: Частота и Громкость (высота 90px)
            egui::TopBottomPanel::bottom("bottom_controls")
            .exact_height(90.0)
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(14, 14, 14))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(40, 40, 40)))
                    .inner_margin(12.0),
            )
            .show(ctx, |ui| {
                ui.columns(2, |columns| {
                    // Единый архитектурный стандарт для всех ячеек нижней панели
                    let module_frame = egui::Frame::new()
                        .fill(egui::Color32::from_rgb(18, 18, 18)) // Чуть светлее фона для ощущения глубины
                        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 45, 45)))
                        .inner_margin(8.0);

                    // Модуль 03 // FREQUENCY
                    module_frame.show(&mut columns[0], |ui| {
                        ui.label(
                            egui::RichText::new("03 // FREQUENCY (HZ)")
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(egui::Color32::from_rgb(255, 0, 51)),
                        );
                        ui.add_space(6.0); // Строго выровненный отступ
                        ui.add(nih_plug_egui::widgets::ParamSlider::for_param(
                            &params.freq,
                            setter,
                        ));
                    });

                    // Модуль 04 // OUT GAIN
                    module_frame.show(&mut columns[1], |ui| {
                        ui.label(
                            egui::RichText::new("04 // OUT GAIN")
                                .monospace()
                                .strong()
                                .size(11.0)
                                .color(egui::Color32::from_rgb(255, 0, 51)),
                        );
                        ui.add_space(6.0); // Строго выровненный отступ
                        ui.add(nih_plug_egui::widgets::ParamSlider::for_param(
                            &params.gain,
                            setter,
                        ));
                    });
                });
            });

            // 3. ЦЕНТРАЛЬНЫЙ ЭКРАН: Динамическая телеметрия
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(10, 10, 10))
                        .inner_margin(0.0),
                )
                .show(ctx, |ui| {
                    // ВАЖНО: Заставляем интерфейс обновляться постоянно (60 FPS) для плавной анимации волны!
                    ui.ctx().request_repaint();

                    let (response, painter) = ui.allocate_painter(ui.available_size(), egui::Sense::hover());
                    let rect = response.rect;

                    // 1. Рисуем сетку осциллографа
                    let stroke_grid = egui::Stroke::new(1.0, egui::Color32::from_rgb(22, 22, 22));
                    for i in 1..4 {
                        let y = rect.top() + (rect.height() / 4.0) * i as f32;
                        painter.line_segment([egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)], stroke_grid);
                    }
                    for i in 1..8 {
                        let x = rect.left() + (rect.width() / 8.0) * i as f32;
                        painter.line_segment([egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())], stroke_grid);
                    }

                    painter.line_segment(
                        [rect.left_center(), rect.right_center()],
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 50, 50)),
                    );

                    // 2. Получаем текущие значения твоих параметров и системное время
                    let time = ui.input(|i| i.time) as f32;
                    let gain = params.gain.value(); // Громкость (влияет на высоту волны)
                    let freq = params.freq.value(); // Частота в Гц (влияет на плотность циклов)

                    // Масштабируем амплитуду по ручке громкости (от 0% до 46% высоты экрана)
                    let amp_scale = (gain * 0.40).clamp(0.0, 0.4);

                    let cycles = (freq.log10() * 10.0 - 11.5).clamp(1.2, 34.0);

                    // Скорость движения волны по экрану (сдвиг фазы со временем)
                    let speed = match params.waveform.value() {
                        Waveform::WhiteNoise => 35.0, // Шум должен агрессивно "кипеть"
                        _ => 2.5,                     // Синус и импульс плавно плывут, как на аналоговом приборе
                    };
                    let time_shift = time * speed;

                    let mut points = Vec::new();
                    let steps = 450; // Детализация линии

                    for i in 0..=steps {
                        let t = i as f32 / steps as f32;
                        let x = rect.left() + t * rect.width();
                        
                        // Основная фаза с учетом ручки FREQ (cycles) и бегущего времени
                        let phase = t * std::f32::consts::TAU * cycles + time_shift;
                        
                        // Нормализуем текущую позицию внутри одного цикла волны в диапазон [0.0 ... 1.0]
                        let p = (phase / std::f32::consts::TAU).fract();

                        let wave_val = match params.waveform.value() {
                            // 1. Синус: гладкая классическая волна
                            Waveform::Sine => phase.sin(),
                            
                            // 2. Треугольник: линейные подъемы и спады без скачков
                            Waveform::Triangle => {
                                if p < 0.5 {
                                    4.0 * p - 1.0
                                } else {
                                    3.0 - 4.0 * p
                                }
                            }
                            
                            // 3. Пила: резкий подъем от -1 до +1 и моментальный сброс
                            Waveform::Sawtooth => 2.0 * p - 1.0,
                            
                            // 4. Квадрат: ровно 50% времени вверху (+1), 50% внизу (-1)
                            Waveform::Square => {
                                if p < 0.5 { 1.0 } else { -1.0 }
                            }
                            
                            // 5. Белый шум: кипящий хаос, привязанный к таймеру
                            Waveform::WhiteNoise => {
                                let seed = (i as f32 * 12.9898) + (time * 60.0).floor() * 78.233;
                                (seed.sin() * 43758.545).fract() * 2.0 - 1.0
                            }
                            
                            // 6. Импульс: идеальный короткий триггер-пик
                            Waveform::Impulse => {
                                // Пик занимает всего 8% от длины волны, остальное время — ровная нулевая линия (0.0)
                                if p < 0.08 {
                                    (1.0 - (p / 0.08)).powf(4.0) // Резкий взлет до 1.0 и плавный спад в 0.0
                                } else {
                                    0.0 // Идеальная тишина (центральная линия осциллографа)
                                }
                            }
                        };

                        // Рассчитываем Y с учетом ручки GAIN
                        let y = rect.center().y - (wave_val * (rect.height() * amp_scale));
                        points.push(egui::pos2(x, y));
                    }

                    // 3. Отрисовываем волну
                    painter.add(egui::Shape::line(
                        points,
                        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 0, 51)),
                    ));

                    // 4. Добавляем HUD-индикаторы в верхние углы экрана
                    painter.text(
                        rect.left_top() + egui::vec2(12.0, 10.0),
                        egui::Align2::LEFT_TOP,
                        format!("02 // TELEMETRY: {:?}", params.waveform.value()).to_uppercase(),
                        egui::FontId::monospace(11.0),
                        egui::Color32::from_rgb(140, 140, 140),
                    );

                    // Выводим текущие параметры в правом углу экрана прямо над волной
                    painter.text(
                        rect.right_top() + egui::vec2(-12.0, 10.0),
                        egui::Align2::RIGHT_TOP,
                        format!("FREQ: {:.1} HZ // GAIN: {:.2}", freq, gain),
                        egui::FontId::monospace(11.0),
                        egui::Color32::from_rgb(255, 0, 51),
                    );
                });
        },
    )
}