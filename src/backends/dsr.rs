use std::sync::Arc;

use libloading::{Library, os::windows::Symbol};
use tracing::{debug, info, instrument, warn};
use windows::{Win32::Foundation::WIN32_ERROR, core::HSTRING};

use crate::{Backend, Error, Features, SynthesizedAudio, UtteranceId, Voice};

/// A Win32 error code, 0 on success.
type StatusFn = unsafe extern "system" fn() -> u32;
/// `dsrController_speakText(text, interrupt)`.
type SpeakFn = unsafe extern "system" fn(*const u16, i32) -> u32;

/// Converts a controller client return value into a `Result`.
fn check(status: u32) -> Result<(), Error> {
    Ok(WIN32_ERROR(status).ok()?)
}

/// Symbols resolved from `dsrControllerClient.dll`.
#[derive(Debug)]
struct Controller {
    test_if_running: Symbol<StatusFn>,
    speak_text: Symbol<SpeakFn>,
    cancel_speech: Symbol<StatusFn>,
    // Declared last so the symbols above, which point into it, drop first.
    _library: Library,
}

// Applications ship the DLL themselves. DSR's SDK names it `dsrControllerClient.dll`
// for both architectures, in separate `x86` and `x64` folders.
const DLL: &str = "dsrControllerClient.dll";

impl Controller {
    fn load() -> Result<Self, libloading::Error> {
        unsafe {
            let library = Library::new(DLL)?;
            let test_if_running = library
                .get::<StatusFn>(b"dsrController_testIfRunning\0")?
                .into_raw();
            let speak_text = library
                .get::<SpeakFn>(b"dsrController_speakText\0")?
                .into_raw();
            let cancel_speech = library
                .get::<StatusFn>(b"dsrController_cancelSpeech\0")?
                .into_raw();
            Ok(Self {
                test_if_running,
                speak_text,
                cancel_speech,
                _library: library,
            })
        }
    }
}

/// DSR (Demirolcen Screen Reader) through its client API:
/// <https://dsr.demirolcen.net/sdk/client-api>.
#[derive(Clone, Debug)]
pub(crate) struct Dsr(Arc<Controller>);

impl Dsr {
    pub(crate) const NAME: &str = "DSR";

    /// Available only while DSR is running and the application ships the
    /// controller client DLL.
    #[instrument(level = "debug", ret)]
    pub(crate) fn is_available() -> bool {
        match Controller::load() {
            Ok(controller) => unsafe { (controller.test_if_running)() == 0 },
            Err(error) => {
                debug!(%error, "loading the DSR controller client failed");
                false
            }
        }
    }

    #[instrument(level = "info", err)]
    pub(crate) fn new() -> Result<Self, Error> {
        let controller = Controller::load().map_err(|error| {
            warn!(%error, "loading the DSR controller client failed");
            Error::BackendUnavailable("the DSR controller client DLL failed to load")
        })?;
        if let Err(error) = WIN32_ERROR(unsafe { (controller.test_if_running)() }).ok() {
            warn!(%error, "DSR did not respond to testIfRunning");
            return Err(Error::BackendUnavailable("DSR is not running"));
        }
        info!("Connected to DSR");
        Ok(Self(Arc::new(controller)))
    }
}

impl Backend for Dsr {
    #[instrument(level = "trace", skip(self))]
    fn supported_features(&self) -> Features {
        Features {
            stop: true,
            ..Default::default()
        }
    }

    #[instrument(level = "debug", skip(self), err)]
    fn speak(&mut self, text: &str, interrupt: bool) -> Result<Option<UtteranceId>, Error> {
        // Unlike NVDA's, DSR's speakText takes the interrupt flag itself.
        let text = HSTRING::from(text);
        check(unsafe { (self.0.speak_text)(text.as_ptr(), i32::from(interrupt)) })?;
        Ok(None)
    }

    #[instrument(level = "debug", skip(self, _text), err)]
    fn synthesize(&mut self, _text: &str) -> Result<SynthesizedAudio, Error> {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err)]
    fn stop(&mut self) -> Result<(), Error> {
        check(unsafe { (self.0.cancel_speech)() })
    }

    #[instrument(level = "debug", skip(self), err)]
    fn pause(&mut self) -> Result<(), Error> {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err)]
    fn resume(&mut self) -> Result<(), Error> {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self), err, ret)]
    fn is_paused(&self) -> Result<bool, Error> {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn min_rate(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn max_rate(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn normal_rate(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err, ret)]
    fn get_rate(&self) -> Result<f32, Error> {
        unimplemented!();
    }

    #[instrument(level = "debug", skip(self, _rate), err)]
    fn set_rate(&mut self, _rate: f32) -> Result<(), Error> {
        unimplemented!();
    }

    #[instrument(level = "trace", skip(self))]
    fn min_pitch(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn max_pitch(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn normal_pitch(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err, ret)]
    fn get_pitch(&self) -> Result<f32, Error> {
        unimplemented!();
    }

    #[instrument(level = "debug", skip(self, _pitch), err)]
    fn set_pitch(&mut self, _pitch: f32) -> Result<(), Error> {
        unimplemented!();
    }

    #[instrument(level = "trace", skip(self))]
    fn min_volume(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn max_volume(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "trace", skip(self))]
    fn normal_volume(&self) -> f32 {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err, ret)]
    fn get_volume(&self) -> Result<f32, Error> {
        unimplemented!();
    }

    #[instrument(level = "debug", skip(self, _volume), err)]
    fn set_volume(&mut self, _volume: f32) -> Result<(), Error> {
        unimplemented!();
    }

    #[instrument(level = "trace", skip(self), err, ret)]
    fn is_speaking(&self) -> Result<bool, Error> {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err, ret)]
    fn voice(&self) -> Result<Option<Voice>, Error> {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self), err)]
    fn voices(&self) -> Result<Vec<Voice>, Error> {
        unimplemented!()
    }

    #[instrument(level = "debug", skip(self, _voice), err)]
    fn set_voice(&mut self, _voice: &Voice) -> Result<(), Error> {
        unimplemented!()
    }
}
