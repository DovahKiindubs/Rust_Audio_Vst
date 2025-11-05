use nih_plug::prelude::*;
use std::sync::Arc;


pub struct MyGain {
    params: Arc<MyParams>,
}

#[derive(Params)]
struct MyParams {
    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for MyParams {
    fn default() -> Self {
        Self {
            gain: FloatParam::new(
                "Gain",
                1.0,
                FloatRange::Linear { min: 0.0, max: 2.0 }
            )
            .with_unit("x")
            .with_smoother(SmoothingStyle::Linear(10.0)),
        }
    }
}

impl Default for MyGain {
    fn default() -> Self {
        Self {
            params: Arc::new(MyParams::default()),
        }
    }
}

impl Plugin for MyGain {
    const NAME: &'static str = "My NIH Plug Plugin";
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

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl InitContext<Self>,) -> bool {true}

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let gain = self.params.gain.value();

        for mut channel in buffer.iter_samples() {
            for  sample in channel.iter_mut() {
                *sample *= gain;
            }
        }
        ProcessStatus::Normal
    }
}

impl Vst3Plugin for MyGain {
    const VST3_CLASS_ID: [u8; 16] = *b"GainMoistestPlug";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}


nih_export_vst3!(MyGain);