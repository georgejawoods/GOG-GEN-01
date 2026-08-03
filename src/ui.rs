use nih_plug::{context::gui::ParamSetter};
use nih_plug_egui::egui::{
    self, Color32, Context, Stroke, vec2, RichText
};
use gog_common::{
    setup_industrial_style, bento_frame, section_header, param_label, bento_button, bento_slider, ACCENT_RED, TEXT_MUTED, TEXT_DARK
};

use crate::{Gen01Params, Waveform};

pub fn build_ui(ctx: &Context, params: &Gen01Params, param_setter: &ParamSetter) {
    // 1. Применяем глобальный стиль на каждый кадр
    setup_industrial_style(ctx);

    // 2. Рисуем главное окно и сетку
    nih_plug_egui::egui::CentralPanel::default().show(ctx, |ui| {
        
        let left_width = 180.0;
        let gap = 4.0;

        ui.horizontal(|ui| {
            // Left menu
            ui.vertical(|ui| {
                // 01 // WAVEFORM
                bento_frame().show(ui, |ui| {
                    ui.set_width(left_width);
                    section_header(ui, "01 // WAVEFORM");
                    
                    let current_wave = params.waveform.value();

                    let mut wave_btn = |label: &str, wave_enum: Waveform| {
                        if bento_button(ui, label, current_wave == wave_enum, Some(ui.available_width())) {
                            param_setter.begin_set_parameter(&params.waveform);
                            param_setter.set_parameter(&params.waveform, wave_enum);
                            param_setter.end_set_parameter(&params.waveform);
                        }
                    ui.add_space(gap);
                    };
                    
                    wave_btn("[ SIN ]", Waveform::Sine);
                    wave_btn("[ TRI ]", Waveform::Triangle);
                    wave_btn("[ SAW ]", Waveform::Sawtooth);
                    wave_btn("[ SQR ]", Waveform::Square);
                    wave_btn("[ SHH ]", Waveform::WhiteNoise);
                    wave_btn("[ IMP ]", Waveform::Impulse);
                    wave_btn("[ PLS ]", Waveform::Pulse);
                    wave_btn("[ FLD ]", Waveform::Fold);
                });

                // 02 // SUB-OSC
                bento_frame().show(ui, |ui| {
                    ui.set_width(left_width);
                    ui.set_min_height(ui.available_height());

                    ui.vertical(|ui| {
                        section_header(ui, "02 // SUB-OSC");

                        let current_sub_wave = params.sub_waveform.value();
                        let wave_name = match current_sub_wave {
                            Waveform::Sine => "[ SIN ]",
                            Waveform::Triangle => "[ TRI ]",
                            Waveform::Sawtooth => "[ SAW ]",
                            Waveform::Square => "[ SQR ]",
                            Waveform::WhiteNoise => "[ SHH ]",
                            Waveform::Impulse => "[ IMP ]",
                            Waveform::Pulse => "[ PLS ]",
                            Waveform::Fold => "[ FLD ]"
                        };

                        ui.add_space(gap);
                        param_label(ui, "WAVE:");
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
                        
                        ui.add_space(gap);
                        param_label(ui, "OCTAVE:");
                        
                        ui.horizontal(|ui| {
                            let current_oct = params.sub_octave.value();
                            let min_oct = -4; 
                            let max_oct = 4;
                            let btn_width = 24.0;
                            let btn_height = 22.0;

                            // КНОПКА "<"
                            let mut left_btn = nih_plug_egui::egui::Button::new("<");
                            if current_oct <= min_oct {
                                left_btn = left_btn.fill(Color32::from_rgb(25, 25, 25)).stroke(Stroke::NONE);
                            }
                            if ui.add_sized(vec2(btn_width, btn_height), left_btn).clicked() && current_oct > min_oct {
                                param_setter.begin_set_parameter(&params.sub_octave);
                                param_setter.set_parameter(&params.sub_octave, current_oct - 1);
                                param_setter.end_set_parameter(&params.sub_octave);
                            }

                            // ТЕКУЩЕЕ ЗНАЧЕНИЕ
                            let label_width = ui.available_width() - btn_width - 8.0; 
                            ui.allocate_ui_with_layout(
                                vec2(label_width, btn_height),
                                nih_plug_egui::egui::Layout::centered_and_justified(nih_plug_egui::egui::Direction::LeftToRight),
                                |ui| {
                                    // Форматируем текст для наглядности (+1, 0, -1)
                                    let text = if current_oct > 0 {
                                        format!("+{} OCT", current_oct)
                                    } else if current_oct == 0 {
                                        "0 OCT".to_string()
                                    } else {
                                        format!("{} OCT", current_oct)
                                    };

                                    ui.label(
                                        RichText::new(text)
                                            .color(Color32::WHITE)
                                            .strong()
                                    );
                                }
                            );

                            // --- КНОПКА ">" (ВВЕРХ) ---
                            let mut right_btn = nih_plug_egui::egui::Button::new(">");
                            if current_oct >= max_oct {
                                right_btn = right_btn.fill(Color32::from_rgb(25, 25, 25)).stroke(Stroke::NONE);
                            }
                            if ui.add_sized(vec2(btn_width, btn_height), right_btn).clicked() && current_oct < max_oct {                  
                                param_setter.begin_set_parameter(&params.sub_octave);
                                param_setter.set_parameter(&params.sub_octave, current_oct + 1);
                                param_setter.end_set_parameter(&params.sub_octave);
                            }
                        });
                        bento_slider(ui, "GAIN:", &params.sub_gain, param_setter, 100.0);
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

                        ui.label(RichText::new(format!("03 // TELEMETRY: {:?}", params.waveform.value()).to_uppercase()).color(TEXT_MUTED));

                        ui.with_layout(nih_plug_egui::egui::Layout::right_to_left(nih_plug_egui::egui::Align::Center), |ui| {
                            ui.label(RichText::new(
                                format!("FREQ: {:.1} Hz   //   GAIN: {:.2}", params.freq.value(), params.gain.value())
                            ).color(TEXT_DARK));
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
                        Stroke::new(2.0, ACCENT_RED),
                    ));
                });

                // FREQUENCY & GAIN
                ui.columns(2,|columns| {
                    // 05 // FREQUENCY
                    bento_frame().show(&mut columns[0], |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_height(ui.available_height());
                        ui.vertical(|ui| {
                            section_header(ui, "05 // FREQUENCY");
                            ui.add(nih_plug_egui::widgets::ParamSlider::for_param(&params.freq, param_setter));
                        });
                    }); 

                    // 06 // OUT GAIN
                    bento_frame().show(&mut columns[1], |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.set_height(ui.available_height());
                        ui.vertical(|ui| {
                            section_header(ui, "06 // OUT GAIN");
                            ui.add(nih_plug_egui::widgets::ParamSlider::for_param(&params.gain, param_setter)); 
                        });
                    });
                });
            });
        });
    });
}