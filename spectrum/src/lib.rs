use nih_plug::prelude::*;
use std::sync::Arc;
use nih_plug_egui::{
    create_egui_editor,
    egui::{self, Vec2},
    resizable_window::ResizableWindow,
    widgets, EguiState,
};

struct Spectrum {
    params: Arc<MyParams>,
}

#[derive(Params)]
struct MyParams {
    #[id = "spectrum"]
    pub spectrum: FloatParam,
}

impl Default for MyParams {
    fn default() -> Self {
        Self {
            spectrum: FloatParam::new(
                "param",
                0.5,
                FloatRange::Linear { min: 0.0, max: 1.0 }
            )
            .with_unit("x")
            .with_smoother(SmoothingStyle::Linear(10.0)),
        }
    }
}

impl Default for Spectrum {
    fn default() -> Self {
        Self {
            params: Arc::new(MyParams::default()),
        }
    }
}

impl Plugin for Spectrum {
    const NAME: &'static str = "Simple Spectrum";

    const VENDOR: &'static str = "DovahKiin";

    const URL: &'static str = "https://github.com/DovahKiin/my_nih_plugin";

    const EMAIL: &'static str = "dovahkiin@example.com";

    const VERSION: &'static str = "0.1.0";

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();

    type BackgroundTask = ();

    fn params(&self) -> std::sync::Arc<dyn nih_plug::prelude::Params> {
        self.params.clone()
    }

    fn process(
        &mut self,
        buffer: &mut nih_plug::prelude::Buffer,
        aux: &mut nih_plug::prelude::AuxiliaryBuffers,
        context: &mut impl nih_plug::prelude::ProcessContext<Self>,
    ) -> nih_plug::prelude::ProcessStatus {
        ProcessStatus::Normal
    }

fn editor(&mut self, _async: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
    let state = EguiState::from_size(560, 300);
    let params = self.params.clone();

    create_egui_editor(
        state,
        params,
        move |ctx, _setter| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Spectrum");
                ui.label("等下这里会显示频谱");
            });
        },
        |_ctx, _setter, _state| {
            // 可选：这里做非实时的小活儿（例如缓慢参数同步、计时器等）
            // 暂时留空即可
        },
    )
}

}

impl Vst3Plugin for Spectrum {
    const VST3_CLASS_ID: [u8; 16] = *b"SpectrumAnalyzer";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Analyzer];
}


nih_export_vst3!(Spectrum);