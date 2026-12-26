//! VST3 processors and controllers use host-allocated messages to exchange
//! state during initialisation, even when the editor is never opened.
use super::*;
use IAttributeList_::AttrID;
use std::{
    collections::HashMap,
    ffi::{CStr, CString},
    sync::Mutex,
};

pub struct Message {
    name: Mutex<CString>,
    attributes: ComPtr<IAttributeList>,
}

impl Default for Message {
    fn default() -> Self {
        Self {
            name: Mutex::default(),
            attributes: ComWrapper::new(Attributes::default()).to_com_ptr().unwrap(),
        }
    }
}

impl Class for Message {
    type Interfaces = (IMessage,);
}

impl IMessageTrait for Message {
    unsafe fn getMessageID(&self) -> FIDString {
        self.name.lock().unwrap().as_ptr()
    }

    unsafe fn setMessageID(&self, id: FIDString) {
        if !id.is_null() {
            *self.name.lock().unwrap() = unsafe { CStr::from_ptr(id) }.to_owned();
        }
    }

    unsafe fn getAttributes(&self) -> *mut IAttributeList {
        self.attributes.as_ptr()
    }
}

enum Attribute {
    Int(i64),
    Float(f64),
    Text(Vec<u16>),
    Bytes(Vec<u8>),
}

#[derive(Default)]
pub struct Attributes(Mutex<HashMap<CString, Attribute>>);

impl Class for Attributes {
    type Interfaces = (IAttributeList,);
}

impl Attributes {
    // VST3 attribute keys are zero-terminated and owned by the caller.
    unsafe fn set(&self, id: AttrID, value: Attribute) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }

        let key = unsafe { CStr::from_ptr(id) }.to_owned();
        self.0.lock().unwrap().insert(key, value);

        kResultOk
    }

    unsafe fn get(&self, id: AttrID, read: impl FnOnce(&Attribute) -> tresult) -> tresult {
        if id.is_null() {
            return kInvalidArgument;
        }

        let key = unsafe { CStr::from_ptr(id) };

        self.0
            .lock()
            .unwrap()
            .get(key)
            .map(read)
            .unwrap_or(kResultFalse)
    }
}

impl IAttributeListTrait for Attributes {
    unsafe fn setInt(&self, id: AttrID, value: i64) -> tresult {
        unsafe { self.set(id, Attribute::Int(value)) }
    }

    unsafe fn getInt(&self, id: AttrID, value: *mut i64) -> tresult {
        unsafe {
            self.get(id, |attr| match attr {
                Attribute::Int(n) if !value.is_null() => {
                    value.write(*n);

                    kResultOk
                }
                _ => kResultFalse,
            })
        }
    }

    unsafe fn setFloat(&self, id: AttrID, value: f64) -> tresult {
        unsafe { self.set(id, Attribute::Float(value)) }
    }

    unsafe fn getFloat(&self, id: AttrID, value: *mut f64) -> tresult {
        unsafe {
            self.get(id, |attr| match attr {
                Attribute::Float(n) if !value.is_null() => {
                    value.write(*n);

                    kResultOk
                }
                _ => kResultFalse,
            })
        }
    }

    unsafe fn setString(&self, id: AttrID, data: *const u16) -> tresult {
        if data.is_null() {
            return kInvalidArgument;
        }

        let mut text = Vec::new();

        unsafe {
            for i in 0..65536 {
                let ch = data.add(i).read();

                if ch == 0 {
                    return self.set(id, Attribute::Text(text));
                }

                text.push(ch);
            }
        }

        kInvalidArgument
    }

    unsafe fn getString(&self, id: AttrID, data: *mut u16, size: u32) -> tresult {
        unsafe {
            self.get(id, |attr| match attr {
                Attribute::Text(text) if !data.is_null() && size >= 2 => {
                    let len = text.len().min(size as usize / 2 - 1);

                    data.copy_from_nonoverlapping(text.as_ptr(), len);
                    data.add(len).write(0);

                    kResultOk
                }
                _ => kResultFalse,
            })
        }
    }

    unsafe fn setBinary(&self, id: AttrID, data: *const c_void, size: u32) -> tresult {
        if data.is_null() {
            return kInvalidArgument;
        }

        let bytes = unsafe { std::slice::from_raw_parts(data.cast(), size as usize) };

        unsafe { self.set(id, Attribute::Bytes(bytes.to_vec())) }
    }

    unsafe fn getBinary(&self, id: AttrID, data: *mut *const c_void, size: *mut u32) -> tresult {
        unsafe {
            self.get(id, |attr| match attr {
                Attribute::Bytes(bytes) if !data.is_null() && !size.is_null() => {
                    data.write(bytes.as_ptr().cast());
                    size.write(bytes.len() as u32);

                    kResultOk
                }
                _ => kResultFalse,
            })
        }
    }
}

#[test]
fn host_allocates_messages_and_copies_attributes() {
    let host = ComWrapper::new(Host)
        .to_com_ptr::<IHostApplication>()
        .unwrap();

    let mut cid = IMessage::IID.map(|n| n as i8);
    let mut iid = cid;
    let mut raw = null_mut();

    unsafe {
        assert_eq!(host.createInstance(&mut cid, &mut iid, &mut raw), kResultOk);

        let msg = ComPtr::<IMessage>::from_raw(raw.cast()).unwrap();
        msg.setMessageID(c"state".as_ptr());

        assert_eq!(CStr::from_ptr(msg.getMessageID()), c"state");

        let attrs = vst3::ComRef::from_raw(msg.getAttributes()).unwrap();
        let key = c"version".as_ptr();
        let mut n = 0;

        assert_eq!(attrs.getInt(key, &mut n), kResultFalse);
        assert_eq!(attrs.setInt(key, 123), kResultOk);
        assert_eq!(attrs.getInt(key, &mut n), kResultOk);
        assert_eq!(n, 123);

        let input = [72u16, 105, 0];
        let mut dest = [1u16; 2];

        assert_eq!(attrs.setString(key, input.as_ptr()), kResultOk);
        assert_eq!(attrs.getString(key, dest.as_mut_ptr(), 4), kResultOk);
        assert_eq!(dest, [72, 0]);
    }
}
