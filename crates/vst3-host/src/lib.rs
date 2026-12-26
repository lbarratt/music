//! Headless, main-thread macOS VST3 instrument hosting for trusted bundles.
//! One stereo main output, one note bus, static edits and stepped probes.
mod messages;
mod module;
mod parameters;
mod process;
mod queue;
mod stream;

pub use parameters::{Applied, Change, Inventory, Parameter};

use music_performance::{BLOCK, Phrase, RATE};
use music_vst3::{ClassId, State};
use std::{ffi::c_void, io, path::Path, ptr::null_mut};
use vst3::{
    Class, ComPtr, ComWrapper, Interface,
    Steinberg::{Vst::*, *},
};

fn check(code: tresult, step: &str) -> io::Result<()> {
    if code != kResultOk {
        return Err(io::Error::other(format!("VST3 {step} returned {code}")));
    }

    Ok(())
}

struct Host;

impl Class for Host {
    type Interfaces = (IHostApplication, IComponentHandler);
}

impl IHostApplicationTrait for Host {
    unsafe fn getName(&self, name: *mut String128) -> tresult {
        if name.is_null() {
            return kInvalidArgument;
        }

        let mut text = [0; 128];

        for (dst, src) in text.iter_mut().zip("Archie".encode_utf16()) {
            *dst = src;
        }

        unsafe { name.write(text) };

        kResultOk
    }

    unsafe fn createInstance(
        &self,
        cid: *mut TUID,
        iid: *mut TUID,
        out: *mut *mut c_void,
    ) -> tresult {
        if cid.is_null() || iid.is_null() || out.is_null() {
            return kInvalidArgument;
        }

        unsafe {
            out.write(null_mut());

            if *cid != *iid {
                return kNoInterface;
            }

            let ptr = match (*cid).map(|v| v as u8) {
                IMessage::IID => ComWrapper::new(messages::Message::default())
                    .to_com_ptr::<IMessage>()
                    .unwrap()
                    .into_raw()
                    .cast(),
                IAttributeList::IID => ComWrapper::new(messages::Attributes::default())
                    .to_com_ptr::<IAttributeList>()
                    .unwrap()
                    .into_raw()
                    .cast(),
                _ => return kNoInterface,
            };

            out.write(ptr);
        }

        kResultOk
    }
}

// A headless render has no automation recorder. State restoration is done
// before processing setup, so changes to bus layout and latency are read there.
impl IComponentHandlerTrait for Host {
    unsafe fn beginEdit(&self, _: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn performEdit(&self, _: ParamID, _: ParamValue) -> tresult {
        kResultOk
    }

    unsafe fn endEdit(&self, _: ParamID) -> tresult {
        kResultOk
    }

    unsafe fn restartComponent(&self, _: i32) -> tresult {
        kNotImplemented
    }
}

fn create<I: Interface>(factory: &ComPtr<IPluginFactory>, cid: &TUID) -> io::Result<ComPtr<I>> {
    let mut ptr = null_mut();

    // createInstance transfers one owned COM reference for the requested IID.
    unsafe {
        check(
            factory.createInstance(cid.as_ptr(), I::IID.as_ptr().cast(), &mut ptr),
            "createInstance",
        )?;

        ComPtr::from_raw(ptr.cast()).ok_or_else(|| io::Error::other("Null plug-in instance"))
    }
}

fn id(cid: TUID) -> ClassId {
    let bytes = cid.map(|x| x as u8);
    let (words, _) = bytes.as_chunks::<4>();

    ClassId(std::array::from_fn(|i| u32::from_be_bytes(words[i])))
}

fn text(bytes: &[i8]) -> String {
    let bytes: Vec<_> = bytes
        .iter()
        .copied()
        .take_while(|&c| c != 0)
        .map(|c| c as u8)
        .collect();

    String::from_utf8_lossy(&bytes).into_owned()
}

fn select(factory: &ComPtr<IPluginFactory>, requested: Option<ClassId>) -> io::Result<PClassInfo> {
    let mut selected = None;

    // PClassInfo is a plain fixed-size out parameter.
    for index in 0..unsafe { factory.countClasses() } {
        let mut info = unsafe { std::mem::zeroed::<PClassInfo>() };

        check(
            unsafe { factory.getClassInfo(index, &mut info) },
            "getClassInfo",
        )?;

        if text(&info.category) != "Audio Module Class"
            || requested.is_some_and(|cid| cid != id(info.cid))
        {
            continue;
        }

        if selected.replace(info).is_some() {
            return Err(io::Error::other(
                "Ambiguous VST3 class. Supply a matching preset",
            ));
        }
    }

    selected.ok_or_else(|| io::Error::other("No matching VST3 audio class in this bundle"))
}

/// ComPtr fields are released before the module's exit hook.
struct Instance {
    component: ComPtr<IComponent>,
    controller: Option<ComPtr<IEditController>>,
    separate: bool,
    connections: Option<(ComPtr<IConnectionPoint>, ComPtr<IConnectionPoint>)>,
    host: ComPtr<IHostApplication>,
}

impl Instance {
    fn new(factory: &ComPtr<IPluginFactory>, cid: &TUID) -> io::Result<Self> {
        let host = ComWrapper::new(Host)
            .to_com_ptr::<IHostApplication>()
            .unwrap();

        let component = create::<IComponent>(factory, cid)?;

        // Keep the context alive through both terminate calls. A single COM
        // object exposing both interfaces needs only one initialize/terminate.
        unsafe {
            check(component.initialize(host.as_ptr().cast()), "initialize")?;
        }

        let mut instance = Self {
            controller: component.cast(),
            component,
            separate: false,
            connections: None,
            host,
        };

        let mut controller_id = [0; 16];

        if instance.controller.is_none()
            && unsafe { instance.component.getControllerClassId(&mut controller_id) } == kResultOk
        {
            let controller = create::<IEditController>(factory, &controller_id)?;

            unsafe {
                check(
                    controller.initialize(instance.host.as_ptr().cast()),
                    "initialize controller",
                )?;
            }

            instance.separate = true;
            instance.controller = Some(controller.clone());

            if let (Some(a), Some(b)) = (
                instance.component.cast::<IConnectionPoint>(),
                controller.cast::<IConnectionPoint>(),
            ) {
                unsafe {
                    check(a.connect(b.as_ptr()), "connect component")?;
                    instance.connections = Some((a.clone(), b.clone()));

                    check(b.connect(a.as_ptr()), "connect controller")?;
                }
            }
        }

        if let Some(controller) = &instance.controller {
            let handler = instance.host.cast::<IComponentHandler>().unwrap();

            check(
                unsafe { controller.setComponentHandler(handler.as_ptr()) },
                "setComponentHandler",
            )?;
        }

        Ok(instance)
    }

    fn restore(&self, state: State<'_>) -> io::Result<()> {
        // Give each call its own cursor at offset zero.
        unsafe {
            check(
                self.component
                    .setState(stream::input(state.processor).as_ptr()),
                "setState",
            )?;

            if let Some(controller) = &self.controller {
                if self.separate {
                    check(
                        controller.setComponentState(stream::input(state.processor).as_ptr()),
                        "setComponentState",
                    )?;
                }

                if let Some(bytes) = state.controller {
                    check(
                        controller.setState(stream::input(bytes).as_ptr()),
                        "controller setState",
                    )?;
                }
            } else if state.controller.is_some() {
                return Err(io::Error::other(
                    "Cannot load controller state without a controller",
                ));
            }
        }

        Ok(())
    }

    fn snapshot(&self, class_id: ClassId) -> io::Result<Vec<u8>> {
        let processor = stream::output(|s| unsafe { self.component.getState(s) })?;

        let controller = self
            .controller
            .as_ref()
            .map(|c| stream::output(|s| unsafe { c.getState(s) }))
            .transpose()?;

        if processor.is_empty() {
            return Err(io::Error::other("Empty processor state"));
        }

        Ok(State {
            class_id,
            processor: &processor,
            controller: controller.as_deref(),
        }
        .to_bytes())
    }
}

impl Drop for Instance {
    fn drop(&mut self) {
        unsafe {
            if let Some((a, b)) = self.connections.take() {
                a.disconnect(b.as_ptr());
                b.disconnect(a.as_ptr());
            }

            if let Some(controller) = &self.controller {
                controller.setComponentHandler(null_mut());
            }

            if self.separate {
                self.controller.as_ref().unwrap().terminate();
            }

            self.component.terminate();
        }
    }
}

pub struct Render {
    pub name: String,
    pub preset: Vec<u8>,
    pub audio: Vec<[f32; 2]>,
    pub latency: usize,
    pub changes: Vec<Applied>,
}

/// Load a trusted local instrument once. Each render starts a fresh instance.
pub struct Instrument(module::Module);

impl Instrument {
    pub fn open(bundle: &Path) -> io::Result<Self> {
        module::Module::open(bundle).map(Self)
    }

    fn load(&self, preset: Option<&[u8]>) -> io::Result<(PClassInfo, Instance)> {
        let state = preset.map(State::parse).transpose()?;
        let factory = self.0.factory();
        let info = select(factory, state.map(|s| s.class_id))?;
        let synth = Instance::new(factory, &info.cid)?;

        if let Some(state) = state {
            synth.restore(state)?;
        }

        Ok((info, synth))
    }

    pub fn render(&self, phrase: &Phrase, preset: Option<&[u8]>) -> io::Result<Render> {
        self.render_with(phrase, preset, &[])
    }

    /// Set controller values on a fresh instance and send matching VST3
    /// parameter points to its processor before the first note.
    pub fn render_with(
        &self,
        phrase: &Phrase,
        preset: Option<&[u8]>,
        edits: &[Change],
    ) -> io::Result<Render> {
        let (info, synth) = self.load(preset)?;
        let changes = synth.apply(edits)?;

        let points: Vec<_> = changes
            .iter()
            .map(|edit| Change {
                id: edit.id,
                normalized: edit.requested,
            })
            .collect();

        let (audio, latency) = process::render(&synth.component, phrase, &points, &[])?;
        let preset = synth.snapshot(id(info.cid))?;

        Ok(Render {
            name: text(&info.name),
            preset,
            audio,
            latency,
            changes,
        })
    }

    /// Probe one parameter per render, keeping the processor alive across steps.
    /// Points are (phrase-relative frame, normalized value) at block boundaries.
    /// The controller is not a record of processor automation. No preset is saved.
    pub fn scan(
        &self,
        phrase: &Phrase,
        preset: &[u8],
        id: u32,
        points: &[(usize, f64)],
    ) -> io::Result<Probe> {
        let (info, synth) = self.load(Some(preset))?;
        let parameters = synth.parameters()?;
        let mut matches = parameters.iter().filter(|p| p.id == id);

        let (Some(parameter), None) = (matches.next(), matches.next()) else {
            return Err(io::Error::other("Unknown or ambiguous parameter ID"));
        };

        let schedule = process::schedule(phrase.frames, parameter, points)?;

        let (audio, latency) = process::render(&synth.component, phrase, &[], &schedule)?;

        Ok(Probe {
            name: text(&info.name),
            audio,
            latency,
        })
    }
}

pub struct Probe {
    pub name: String,
    pub audio: Vec<[f32; 2]>,
    pub latency: usize,
}
