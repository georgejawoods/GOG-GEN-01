use nih_plug::{context::gui::ParamSetter};
use nih_plug_egui::egui::{
    self, Color32, Context, CornerRadius, FontId, Frame, Margin, Stroke, Visuals, vec2
};

use crate::{GogGen01Params, Waveform};

pub fn setup_industrial_style(ctx: &Context) {
    let mut style = (*ctx.style()).clone();
    let mut visuals = Visuals::dark();

    // --- Цветовая палитра ---
    let bg_color = Color32::from_rgb(17, 17, 17);      
    let panel_color = Color32::from_rgb(35, 35, 35);    
    let accent_red = Color32::from_rgb(220, 50, 50);       
    let text_light = Color32::from_rgb(220, 220, 220);  

    // Устанавливаем цвета фона
    visuals.window_fill = bg_color;
    visuals.panel_fill = bg_color;

    // --- Настройка виджетов (кнопки, слайдеры) ---
    let corner_radius = CornerRadius::same(2);

    // Неактивное состояние
    visuals.widgets.inactive.bg_fill = panel_color;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_gray(60));
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_gray(180));
    visuals.widgets.inactive.corner_radius = corner_radius;

    // Состояние при наведении (Hover)
    visuals.widgets.hovered.bg_fill = Color32::from_gray(55);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_gray(90));
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, text_light);
    visuals.widgets.hovered.corner_radius = corner_radius;

    // Активное состояние (Нажато / Выбрано)
    visuals.widgets.active.bg_fill = accent_red;

    visuals.selection.bg_fill = accent_red;

    style.visuals = visuals;
    style.override_font_id = Some(FontId::monospace(14.0));

    ctx.set_style(style);
}

pub fn bento_frame() -> Frame {
    Frame {
        inner_margin: Margin::same(12), // Отступ внутри блока до контента
        outer_margin: Margin::same(4),  // Отступ снаружи блока до соседних блоков
        corner_radius: CornerRadius::same(4),    // Скругление углов самой панели
        fill: Color32::from_rgb(22, 22, 24), // Цвет фона блока
        stroke: Stroke::new(1.5, Color32::from_rgb(40, 40, 45)), // Темная жесткая обводка для создания "глубины"
        ..Default::default()
    }
}

pub fn build_ui(ctx: &Context, params: &GogGen01Params, param_setter: &ParamSetter) {
    // 1. Применяем глобальный стиль на каждый кадр
    setup_industrial_style(ctx);

    // 2. Рисуем главное окно и сетку
    nih_plug_egui::egui::CentralPanel::default().show(ctx, |ui| {
        
        let left_width = 170.0;
        let gap = 4.0;

        ui.horizontal(|ui| {
            // Left menu
            ui.vertical(|ui| {
                // 01 // WAVEFORM
                bento_frame().show(ui, |ui| {
                    ui.set_width(left_width);
                    ui.set_min_height(ui.available_height());
                    ui.label("01 // WAVEFORM");
                    ui.add_space(10.0);

                    let wave_button = |ui: &mut nih_plug_egui::egui::Ui, label: &str, wave_enum: Waveform| {
                        let is_selected = params.waveform.value() == wave_enum;
                        
                        let text_color = if is_selected {
                            Color32::WHITE
                        } else {
                            ui.visuals().widgets.inactive.fg_stroke.color
                        };

                        let mut button = nih_plug_egui::egui::Button::new(
                            nih_plug_egui::egui::RichText::new(label).color(text_color)
                        );

                        if is_selected {
                            button = button
                                .fill(Color32::from_rgb(220, 50, 50))
                                .stroke(Stroke::NONE);
                        }

                        // Фиксируем ширину кнопки под панель
                        if ui.add_sized(vec2(ui.available_width(), 24.0), button).clicked() {
                            param_setter.begin_set_parameter(&params.waveform);
                            param_setter.set_parameter(&params.waveform, wave_enum);
                            param_setter.end_set_parameter(&params.waveform);
                        }
                        ui.add_space(gap);
                    };

                    wave_button(ui, "[ SIN ]", Waveform::Sine);
                    wave_button(ui, "[ TRI ]", Waveform::Triangle);
                    wave_button(ui, "[ SAW ]", Waveform::Sawtooth);
                    wave_button(ui, "[ SQR ]", Waveform::Square);
                    wave_button(ui, "[ SHH ]", Waveform::WhiteNoise);
                    wave_button(ui, "[ IMP ]", Waveform::Impulse);
                    wave_button(ui, "[ PLS ]", Waveform::Pulse);
                    wave_button(ui, "[ FLD ]", Waveform::Fold);
                });

                // 02 // SUB-OSC
                bento_frame().show(ui, |ui| {
                    ui.set_width(left_width);
                    ui.set_min_height(ui.available_height());

                    ui.vertical(|ui| {
                        ui.label(nih_plug_egui::egui::RichText::new("02 // SUB-OSC").color(Color32::from_rgb(150, 150, 150)));

                        let current_sub_wave = params.sub_waveform.value();
                        let wave_name = match current_sub_wave {
                            Waveform::Sine => "[ SIN ]",
                            Waveform::Triangle => "[ TRI ]",
                            Waveform::Sawtooth => "[ SAW ]",
                            Waveform::Square => "[ SQR ]",
                            Waveform::WhiteNoise => "[ SHH ]",
                            Waveform::Impulse => "[ IMP ]",
                            Waveform::Pulse => "[ PLS ]",
                            Waveform::Fold => "[ FLD ],"
                        };

                        ui.label(nih_plug_egui::egui::RichText::new("WAVE:").size(10.0).color(Color32::from_rgb(100, 100, 105)));
                        nih_plug_egui::egui::ComboBox::from_id_salt("sub_wave_combo")
                            .selected_text(wave_name)
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                let mut add_wave = |label: &str, wave_enum: Waveform| {
                                    if ui.selectable_label(current_sub_wave == wave_enum, label).clicked() {
                                        param_setter.begin_set_parameter(&params.sub_waveform);
                                        param_setter.set_parameter(&params.sub_waveform, wave_enum);
                                        param_setter.end_set_parameter(&params.sub_waveform);
                                    }
                                };
                                add_wave("[ SIN ]", Waveform::Sine);
                                add_wave("[ TRI ]", Waveform::Triangle);
                                add_wave("[ SAW ]", Waveform::Sawtooth);
                                add_wave("[ SQR ]", Waveform::Square);
                                add_wave("[ SHH ]", Waveform::WhiteNoise);
                                add_wave("[ IMP ]", Waveform::Impulse);
                                add_wave("[ PLS ]", Waveform::Pulse);
                                add_wave("[ FLD ]", Waveform::Fold);
                            });

                        ui.label(nih_plug_egui::egui::RichText::new("OCTAVE:").size(10.0).color(Color32::from_rgb(100, 100, 105)));

                        ui.horizontal(|ui| {
                            let mut add_oct = |label: &str, oct_val: i32| {
                                let is_selected = params.sub_octave.value() == oct_val;
                                let btn_width = (ui.available_width() - 8.0) / 3.0;

                                let text_color = if is_selected {
                                    Color32::WHITE
                                } else {
                                    ui.visuals().widgets.inactive.fg_stroke.color
                                };

                                let mut button = nih_plug_egui::egui::Button::new(
                                    nih_plug_egui::egui::RichText::new(label).color(text_color)
                                );

                                if is_selected {
                                    button = button
                                        .fill(Color32::from_rgb(220, 50, 50))
                                        .stroke(Stroke::NONE);
                                }

                                if ui.add_sized(vec2(btn_width, 22.0), button).clicked() {
                                    param_setter.begin_set_parameter(&params.sub_octave);
                                    param_setter.set_parameter(&params.sub_octave, oct_val);
                                    param_setter.end_set_parameter(&params.sub_octave);
                                }
                            };
                            add_oct("-1", -1);
                            add_oct("-2", -2);
                            add_oct("-3", -3);
                        });

                        ui.add_space(4.0);
                        ui.label(nih_plug_egui::egui::RichText::new("GAIN").size(10.0).color(Color32::from_rgb(100, 100, 105)));

                        ui.add(nih_plug_egui::widgets::ParamSlider::for_param(
                            &params.sub_gain, 
                            param_setter,
                        ));
                    });
                });
            });

            // --- ПРАВАЯ КОЛОНКА ---
            ui.vertical(|ui| {
                // 03 // TELEMETRY
                bento_frame().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_height(20.0);
                        ui.label(nih_plug_egui::egui::RichText::new(format!("03 // TELEMETRY: {:?}", params.waveform.value()).to_uppercase()).color(Color32::from_rgb(150, 150, 150)));

                        ui.with_layout(nih_plug_egui::egui::Layout::right_to_left(nih_plug_egui::egui::Align::Center), |ui| {
                            ui.label(nih_plug_egui::egui::RichText::new(
                                format!("FREQ: {:.1} Hz   //   GAIN: {:.2}", params.freq.value(), params.gain.value())
                            ).color(Color32::from_rgb(100, 100, 105)));
                        });
                    });
                });

                // 04 // OSCILLOSCOPE
                bento_frame().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_height(300.0);
                    ui.label("04 // OSCILLOSCOPE AREA");

                    ui.ctx().request_repaint();

                    let (response, painter) = ui.allocate_painter(ui.available_size(), nih_plug_egui::egui::Sense::hover());
                    let rect = response.rect;

                    let stroke_grid = Stroke::new(1.0, Color32::from_rgb(50, 50, 55));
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
                        Stroke::new(1.0, Color32::from_rgb(60, 60, 65)),
                    );

                    let time = ui.input(|i| i.time) as f32;
                    let gain = params.gain.value();
                    let freq = params.freq.value();

                    let amp_scale = (gain * 0.40).clamp(0.0, 0.4);
                    let cycles = (freq.log10() * 10.0 - 11.5).clamp(1.2, 34.0);

                    let speed = match params.waveform.value() {
                        Waveform::WhiteNoise => 35.0,
                        _ => 2.5,
                    };
                    let time_shift = time * speed;

                    let mut points = Vec::new();
                    let steps = 450;

                    for i in 0..=steps {
                        let t = i as f32 / steps as f32;
                        let x = rect.left() + t * rect.width();

                        let phase = t * std::f32::consts::TAU * cycles + time_shift;
                        let p = (phase / std::f32::consts::TAU).fract();

                        let wave_val = match params.waveform.value() {
                            Waveform::Sine => phase.sin(),
                            Waveform::Triangle => {
                                if p < 0.5 {
                                    4.0 * p - 1.0
                                } else {
                                    3.0 - 4.0 * p
                                }
                            }
                            Waveform::Sawtooth => 2.0 * p - 1.0,
                            Waveform::Square => {
                                if p < 0.5 { 1.0 } else { -1.0 }
                            }
                            Waveform::WhiteNoise => {
                                let seed = (i as f32 * 12.9898) + (time * 60.0).floor() * 78.233;
                                (seed.sin() * 43758.545).fract() * 2.0 - 1.0
                            }
                            Waveform::Impulse => {
                                if p < 0.08 {
                                    (1.0 - (p / 0.08)).powf(4.0)
                                } else {
                                    0.0
                                }
                            }
                            Waveform::Pulse => {
                                if p < 0.25 { 1.0 } else { -1.0 }
                            }
                            Waveform::Fold => {
                                ((p * std::f32::consts::TAU).sin() * 2.5).sin()
                            }
                        };

                        let y = rect.center().y - (wave_val * (rect.height() * amp_scale));
                        points.push(nih_plug_egui::egui::pos2(x, y));
                    }

                    painter.add(nih_plug_egui::egui::Shape::line(
                        points, 
                        Stroke::new(2.0, Color32::from_rgb(220, 50, 50)),
                    ));
                });

                // FREQUENCY & GAIN
                ui.columns(2,|columns| {
                    // 05 // FREQUENCY
                    bento_frame().show(&mut columns[0], |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_height(ui.available_height());
                        ui.vertical(|ui| {
                            ui.label(nih_plug_egui::egui::RichText::new("05 // FREQUENCY").color(Color32::from_rgb(150, 150, 150)));

                            ui.add(nih_plug_egui::widgets::ParamSlider::for_param(
                                &params.freq, 
                                param_setter,
                            ));
                        });
                    }); 

                    // 06 // OUT GAIN
                    bento_frame().show(&mut columns[1], |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_height(ui.available_height());
                    ui.vertical(|ui| {
                        ui.label(nih_plug_egui::egui::RichText::new("06 // OUT GAIN").color(Color32::from_rgb(150, 150, 150)));

                        ui.add(nih_plug_egui::widgets::ParamSlider::for_param(
                            &params.gain, 
                            param_setter,
                            )); 
                        });
                    });
                });
            });
        });
    });
}