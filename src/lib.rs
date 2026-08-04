use nih_plug::prelude::*;
use nih_plug_egui::{EguiState, create_egui_editor};
use std::sync::Arc;

mod ui;

#[derive(Enum, PartialEq, Clone, Copy, Debug)]
pub enum Waveform {
    Sine,
    Triangle,
    Sawtooth,
    Square,
    WhiteNoise,
    Impulse,
    Pulse,
    Fold,
}

// Структура плагина
pub struct Gen01 {
    params: Arc<Gen01Params>,
    editor_state: Arc<EguiState>,
    sample_rate: f32,
    phase: f32,
    sub_phase: f32,
    noise_seed: u32,
}

// Параметры (крутилки-вертелки)
#[derive(Params)]
struct Gen01Params {
    #[persist = "editor-state"]
    pub editor_state: Arc<EguiState>,

    #[id = "wave"]
    pub waveform: EnumParam<Waveform>,

    #[id = "freq"]
    pub freq: FloatParam,

    #[id = "gain"]
    pub gain: FloatParam,

    #[id = "sub_gain"]
    pub sub_gain: FloatParam,

    #[id = "sub_waveform"]
    pub sub_waveform: EnumParam<Waveform>,

    #[id = "sub_octave"]
    pub sub_octave: IntParam,
}

impl Default for Gen01Params {
    fn default() -> Self {
        Self {
            editor_state: EguiState::from_size(850, 535),

            waveform: EnumParam::new("Waveform", Waveform::Sine),

            freq: FloatParam::new(
                "Frequency",
                410.0,
                FloatRange::Skewed { 
                    min: 20.0, 
                    max: 20000.0, 
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
	        .with_unit(" Hz")
	        .with_step_size(0.1)
	        .with_smoother(SmoothingStyle::Logarithmic(50.0)),
	    
            gain: FloatParam::new(
                "Gain",
                0.1,
                FloatRange::Linear { 
                    min: 0.0,
                    max: 1.0, 
                },
            ) 
	        .with_step_size(0.01)
            .with_smoother(SmoothingStyle::Linear(10.0)),

            sub_gain: FloatParam::new(
                "Sub Gain", 
                0.0, 
            FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_unit(" %")
            .with_value_to_string(nih_plug::formatters::v2s_f32_percentage(2))
            .with_smoother(SmoothingStyle::Linear(10.0)),

            sub_waveform: EnumParam::new("Sub Waveform", Waveform::Sine),

            sub_octave: IntParam::new(
                "Sub Octave", 
                -1, 
                IntRange::Linear { min: -4, max: 4 },    
            ),   
        }
    }
}

impl Default for Gen01 {
    fn default() -> Self {
        Self { 
            params: Arc::new(Gen01Params::default()),
            editor_state: EguiState::from_size(850, 535),
            sample_rate: 44100.0,
            phase: 0.0,
            sub_phase: 0.0,
            noise_seed: 34502,
        }
    }
}

impl Plugin for Gen01 {
    // Фирменные метаданные
    const NAME: &'static str = "GOG // GEN-01";
    const VENDOR: &'static str = "GOGIK";
    const URL: &'static str = "https://gogik-audio.github.io";
    const EMAIL: &'static str = "gogik.audio@gmail.com";

    const VERSION: &'static str = "0.1.0";

    // Работа со стерео-сигналом (2 in, 2 out)
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZeroU32::new(2),
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();

        create_egui_editor(
            self.editor_state.clone(),
            (), 
            |_, _| {}, 
            move |egui_ctx, param_setter, _state| {
                ui::build_ui(egui_ctx, &params, param_setter);
            },
        )
    }

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate as f32;
        true
    }

    fn reset(&mut self) {
        self.phase = 0.0;
    }

    // Аудио-цикл
    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        for channel_samples in buffer.iter_samples() {
            // Расчёт сдвига фазы за один сэмпл
            let freq = self.params.freq.smoothed.next();
            let ui_gain = self.params.gain.smoothed.next();
            let sub_gain = self.params.sub_gain.smoothed.next();
            let sub_wave = self.params.sub_waveform.value();
            let sub_oct = self.params.sub_octave.value();
            let safe_gain = ui_gain * 0.5;
            let waveform = self.params.waveform.value();

            let sub_freq_mult = 2.0_f32.powi(sub_oct);
            let phase_delta = freq / self.sample_rate;

            // Генерация значения синуса [-1.0 .. 1.0] (TAU = 2*PI)
            let mut sample = match waveform {
                Waveform::Sine => {
                    (self.phase * std::f32::consts::TAU).sin()
                }
                Waveform::Triangle => {
                    if self.phase < 0.5 {
                        4.0 * self.phase - 1.0
                    } else {
                        3.0 - 4.0 * self.phase
                    }
                }
                Waveform::Sawtooth => {
                    2.0 * self.phase - 1.0
                }
                Waveform::Square => {
                    if self.phase < 0.5 { 1.0 } else { -1.0 }
                }
                Waveform::WhiteNoise => {
                    self.noise_seed = self.noise_seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    (self.noise_seed as f32 / u32::MAX as f32) * 2.0 - 1.0
                }
                Waveform::Impulse => {
                    if self.phase < phase_delta { 1.0 } else { 0.0 }
                }
                Waveform::Pulse => {
                    if self.phase < 0.25 { 1.0 } else { -1.0 }
                }
                Waveform::Fold => {
                    ((self.phase * std::f32::consts::TAU).sin() * 2.5).sin()
                }
            };

            let sub_sample = match sub_wave {
                Waveform::Sine => (self.sub_phase * std::f32::consts::TAU).sin(),
                Waveform::Triangle => {
                    if self.sub_phase < 0.5 { 4.0 * self.sub_phase - 1.0 } else { 3.0 - 4.0 * self.sub_phase }
                }
                Waveform::Sawtooth => 2.0 * self.sub_phase - 1.0,
                Waveform::Square => {
                    if self.sub_phase < 0.5 { 1.0 } else { -1.0 }
                }
                Waveform::WhiteNoise => {
                    let noise = (self.noise_seed as f32 / u32::MAX as f32) * 2.0 - 1.0;
                    self.noise_seed = self.noise_seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    noise
                }
                Waveform::Impulse => {
                    if self.sub_phase < (phase_delta * sub_freq_mult) { 1.0 } else { 0.0 }
                }
                Waveform::Pulse => {
                    if self.sub_phase < 0.25 { 1.0 } else { -1.0 }
                }
                Waveform::Fold => {
                    ((self.sub_phase * std::f32::consts::TAU).sin() * 2.5).sin()
                }
            };

            sample += sub_sample * sub_gain;

            // Ослабляем громкость до -20 дБ
            sample *= safe_gain;

            // Двигаем фазу вперёд и зацикливаем её в диапазоне [0.0, 1.0]
            self.phase += phase_delta;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
            }

            self.sub_phase += phase_delta * sub_freq_mult;
            if self.sub_phase >= 1.0 {
                self.sub_phase -= 1.0;
            }

            // Записываем сэмпл в стерео канал
            for sample_ref in channel_samples {
                *sample_ref = sample;
            }

        }

        ProcessStatus::Normal
    }
}

// Экспорт в VST3 и CLAP
// Реализация для VST3
impl Vst3Plugin for Gen01 {
    const VST3_CLASS_ID: [u8; 16] = *b"GogikGen01Plg001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Tools,
    ];
}

// Реализация для CLAP
impl ClapPlugin for Gen01 {
    const CLAP_ID: &'static str = "audio.gogik.gen-01";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("GOGIK Test Signal Generator");
    const CLAP_MANUAL_URL: Option<&'static str> = Some("https://gogik-audio.github.io");
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Utility,
    ];
}

nih_export_vst3!(Gen01);
nih_export_clap!(Gen01);