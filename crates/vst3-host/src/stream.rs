//! The plug-in gets a reference-counted stream with its own seek position.
//! No Rust borrows of the buffer survive a call into the plug-in.
use std::{
    ffi::c_void,
    io::{self, Cursor, Seek, SeekFrom, Write},
    sync::Mutex,
};
use vst3::{Class, ComPtr, ComWrapper, Steinberg::*};

const LIMIT: u64 = 128 * 1024 * 1024;

struct Stream(Mutex<Cursor<Vec<u8>>>);

impl Class for Stream {
    type Interfaces = (IBStream,);
}

pub fn input(bytes: &[u8]) -> ComPtr<IBStream> {
    ComWrapper::new(Stream(Mutex::new(Cursor::new(bytes.to_vec()))))
        .to_com_ptr()
        .unwrap()
}

pub fn output(save: impl FnOnce(*mut IBStream) -> tresult) -> io::Result<Vec<u8>> {
    let buffer = ComWrapper::new(Stream(Mutex::new(Cursor::default())));
    let stream = buffer.to_com_ptr::<IBStream>().unwrap();

    super::check(save(stream.as_ptr()), "getState")?;

    let bytes = buffer.0.lock().unwrap().get_ref().clone();

    Ok(bytes)
}

// The caller of these COM callbacks supplies a buffer of the stated size and
// an optional count pointer. Reject invalid lengths before constructing slices.
impl IBStreamTrait for Stream {
    unsafe fn read(&self, dst: *mut c_void, size: i32, count: *mut i32) -> tresult {
        if dst.is_null() || size < 0 {
            return kInvalidArgument;
        }

        let mut cursor = self.0.lock().unwrap();

        let view = cursor
            .get_ref()
            .get(cursor.position() as usize..)
            .unwrap_or_default();

        let len = view.len().min(size as usize);

        // Foreign output storage can be uninitialised.
        unsafe {
            std::ptr::copy_nonoverlapping(view.as_ptr(), dst.cast(), len);

            if !count.is_null() {
                count.write(len as i32);
            }
        }

        let pos = cursor.position();
        cursor.set_position(pos + len as u64);

        if len == 0 && size > 0 {
            kResultFalse
        } else {
            kResultOk
        }
    }

    unsafe fn write(&self, src: *mut c_void, size: i32, count: *mut i32) -> tresult {
        let mut cursor = self.0.lock().unwrap();

        if src.is_null() || size < 0 || cursor.position() + size as u64 > LIMIT {
            return kInvalidArgument;
        }

        let src = unsafe { std::slice::from_raw_parts(src.cast(), size as usize) };

        if cursor.write_all(src).is_err() {
            return kResultFalse;
        }

        if !count.is_null() {
            unsafe { count.write(size) };
        }

        kResultOk
    }

    unsafe fn seek(&self, offset: i64, mode: i32, pos: *mut i64) -> tresult {
        let from = match mode {
            0 if offset >= 0 => SeekFrom::Start(offset as u64),
            1 => SeekFrom::Current(offset),
            2 => SeekFrom::End(offset),
            _ => return kInvalidArgument,
        };

        let mut cursor = self.0.lock().unwrap();
        let before = cursor.position();

        let Ok(next) = cursor.seek(from) else {
            return kInvalidArgument;
        };

        if next > LIMIT {
            cursor.set_position(before);

            return kInvalidArgument;
        }

        if !pos.is_null() {
            unsafe { pos.write(next as i64) };
        }

        kResultOk
    }

    unsafe fn tell(&self, pos: *mut i64) -> tresult {
        if pos.is_null() {
            return kInvalidArgument;
        }

        unsafe { pos.write(self.0.lock().unwrap().position() as i64) };

        kResultOk
    }
}

#[test]
fn state_stream_handles_partial_reads_and_backpatches() {
    use std::ptr::null_mut;

    let saved = output(|p| unsafe {
        let stream = vst3::ComRef::from_raw(p).unwrap();
        let mut bytes = *b"hello";

        assert_eq!(
            stream.write(bytes.as_mut_ptr().cast(), 5, null_mut()),
            kResultOk
        );

        assert_eq!(stream.seek(-1, 2, null_mut()), kResultOk);

        stream.write(bytes.as_mut_ptr().cast(), 1, null_mut())
    })
    .unwrap();

    assert_eq!(saved, b"hellh");

    let reader = input(&saved);
    let mut bytes = [0u8; 8];
    let mut count = 0;

    unsafe {
        assert_eq!(
            reader.read(bytes.as_mut_ptr().cast(), 8, &mut count),
            kResultOk
        );

        assert_eq!(count, 5);
        assert_eq!(reader.seek(-6, 1, null_mut()), kInvalidArgument);

        assert_eq!(
            reader.read(bytes.as_mut_ptr().cast(), 8, &mut count),
            kResultFalse
        );

        assert_eq!(count, 0);
    }
}
