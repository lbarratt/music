//! macOS VST3 bundle entry points. Keep code mapped until process exit as
//! vendor frameworks can retain Objective-C classes after bundleExit.
use super::*;
use std::{ffi::c_void, ptr::null};

type Ref = *const c_void;
type Entry = unsafe extern "C" fn(Ref) -> bool;
type Exit = unsafe extern "C" fn() -> bool;
type Factory = unsafe extern "C" fn() -> *mut IPluginFactory;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFURLCreateFromFileSystemRepresentation(
        alloc: Ref,
        data: *const u8,
        size: isize,
        directory: u8,
    ) -> Ref;
    fn CFStringCreateWithCString(alloc: Ref, text: *const i8, encoding: u32) -> Ref;
    fn CFBundleCreate(alloc: Ref, url: Ref) -> Ref;
    fn CFBundleLoadExecutable(bundle: Ref) -> u8;
    fn CFBundleGetFunctionPointerForName(bundle: Ref, name: Ref) -> Ref;
    fn CFRelease(value: Ref);
    fn pthread_main_np() -> i32;
}

struct Owned(Ref);

impl Owned {
    fn new(value: Ref) -> io::Result<Self> {
        if value.is_null() {
            return Err(io::Error::other("Invalid VST3 bundle or string"));
        }

        Ok(Self(value))
    }

    fn function(&self, name: &std::ffi::CStr) -> io::Result<Ref> {
        let key =
            Owned::new(unsafe { CFStringCreateWithCString(null(), name.as_ptr(), 0x08000100) })?;
        let value = unsafe { CFBundleGetFunctionPointerForName(self.0, key.0) };

        if value.is_null() {
            return Err(io::Error::other(format!("Missing VST3 export {name:?}")));
        }

        Ok(value)
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) };
    }
}

pub struct Module {
    _bundle: Owned,
    exit: Exit,
    factory: Option<ComPtr<IPluginFactory>>,
}

impl Module {
    pub fn open(path: &Path) -> io::Result<Self> {
        if unsafe { pthread_main_np() } == 0
            || !path.is_dir()
            || path.extension().is_none_or(|ext| ext != "vst3")
        {
            return Err(io::Error::other(
                "Expected a VST3 bundle on the macOS main thread",
            ));
        }

        let path = path.canonicalize()?;
        let bytes = path.as_os_str().as_encoded_bytes();

        // Only load trusted local bundles implementing Steinberg's macOS ABI.
        unsafe {
            let url = Owned::new(CFURLCreateFromFileSystemRepresentation(
                null(),
                bytes.as_ptr(),
                bytes.len() as isize,
                1,
            ))?;
            let bundle = Owned::new(CFBundleCreate(null(), url.0))?;

            if CFBundleLoadExecutable(bundle.0) == 0 {
                return Err(io::Error::other(format!("Cannot load {}", path.display())));
            }

            let entry: Entry = std::mem::transmute(bundle.function(c"bundleEntry")?);
            let exit: Exit = std::mem::transmute(bundle.function(c"bundleExit")?);
            let get: Factory = std::mem::transmute(bundle.function(c"GetPluginFactory")?);

            if !entry(bundle.0) {
                return Err(io::Error::other("VST3 bundleEntry failed"));
            }

            let mut module = Self {
                _bundle: bundle,
                exit,
                factory: None,
            };

            module.factory = ComPtr::from_raw(get());

            if module.factory.is_none() {
                return Err(io::Error::other("No VST3 factory"));
            }

            Ok(module)
        }
    }

    pub fn factory(&self) -> &ComPtr<IPluginFactory> {
        self.factory.as_ref().unwrap()
    }
}

impl Drop for Module {
    fn drop(&mut self) {
        self.factory.take();

        unsafe { (self.exit)() };
    }
}
