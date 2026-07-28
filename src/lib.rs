use nih_plug::prelude::*;
use std::sync::Arc;

// Структура плагина
struct GogGen01 {
    params: Arc<GogGen01Params>,
}

// Параметры (крутилки-вертелки)
#[derive(Params)]
struct GogGen01Params {}

impl Default for GogGen01 {
    fn default() -> Self {
        Self { 
            params: Arc::new(GogGen01Params {}), 
        }
    }
}

impl Plugin for GogGen01 {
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

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    // Аудио-цикл
    fn process(
        &mut self,
        _buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus
    {
        ProcessStatus::Normal
    }
}

// Экспорт в VST3 и CLAP
// Реализация для VST3
impl Vst3Plugin for GogGen01 {
    const VST3_CLASS_ID: [u8; 16] = *b"GogikGen01Plg001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Fx,
        Vst3SubCategory::Tools,
    ];
}

// Реализация для CLAP
impl ClapPlugin for GogGen01 {
    const CLAP_ID: &'static str = "audio.gogik.gen-01";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("GOGIK Test Signal Generator");
    const CLAP_MANUAL_URL: Option<&'static str> = Some("https://gogik-audio.github.io");
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Utility,
    ];
}

nih_export_vst3!(GogGen01);
nih_export_clap!(GogGen01);