//! Immutable IParameterChanges for the start of the preroll. Each parameter
//! has one point at offset zero. The host owns the queues through process().
use super::*;

struct Point(Change);

impl Class for Point {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for Point {
    unsafe fn getParameterId(&self) -> ParamID {
        self.0.id
    }

    unsafe fn getPointCount(&self) -> i32 {
        1
    }

    unsafe fn getPoint(&self, index: i32, offset: *mut i32, value: *mut ParamValue) -> tresult {
        if index != 0 || offset.is_null() || value.is_null() {
            return kInvalidArgument;
        }

        // getPoint supplies a writable offset and value for this call.
        unsafe {
            offset.write(0);
            value.write(self.0.normalized);
        }

        kResultOk
    }

    unsafe fn addPoint(&self, _: i32, _: ParamValue, _: *mut i32) -> tresult {
        kNotImplemented
    }
}

struct Changes(Vec<ComPtr<IParamValueQueue>>);

impl Class for Changes {
    type Interfaces = (IParameterChanges,);
}

impl IParameterChangesTrait for Changes {
    unsafe fn getParameterCount(&self) -> i32 {
        self.0.len() as i32
    }

    unsafe fn getParameterData(&self, index: i32) -> *mut IParamValueQueue {
        self.0
            .get(index as usize)
            .map_or(null_mut(), ComPtr::as_ptr)
    }

    unsafe fn addParameterData(&self, _: *const ParamID, _: *mut i32) -> *mut IParamValueQueue {
        null_mut()
    }
}

pub(super) fn input(changes: &[Change]) -> Option<ComPtr<IParameterChanges>> {
    if changes.is_empty() {
        return None;
    }

    let points = changes
        .iter()
        .map(|&change| ComWrapper::new(Point(change)).to_com_ptr().unwrap())
        .collect();

    ComWrapper::new(Changes(points)).to_com_ptr()
}

#[test]
fn the_processor_receives_one_point_per_id() {
    assert!(input(&[]).is_none());

    let queues = input(&[
        Change {
            id: 37,
            normalized: 0.0,
        },
        Change {
            id: 1001005,
            normalized: 0.59,
        },
    ])
    .unwrap();

    unsafe {
        assert_eq!(queues.getParameterCount(), 2);
        assert!(queues.getParameterData(-1).is_null());
        assert!(queues.getParameterData(2).is_null());

        let q = vst3::ComRef::from_raw(queues.getParameterData(1)).unwrap();
        let mut offset = -1;
        let mut value = 0.0;

        assert_eq!(q.getParameterId(), 1001005);
        assert_eq!(q.getPointCount(), 1);
        assert_eq!(q.getPoint(0, &mut offset, &mut value), kResultOk);
        assert_eq!((offset, value), (0, 0.59));
        assert_eq!(q.getPoint(1, &mut offset, &mut value), kInvalidArgument);
        assert_eq!(q.getPoint(0, null_mut(), &mut value), kInvalidArgument);
    }
}
