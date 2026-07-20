use crate::sync::atomic::AtomicPtr;
use core::sync::atomic::Ordering;

pub(crate) struct HazPtrRecord {
    pub(crate) ptr: AtomicPtr<u8>,
    pub(crate) next: AtomicPtr<HazPtrRecord>,
    pub(crate) available_next: AtomicPtr<HazPtrRecord>,
}

impl HazPtrRecord {
    pub(crate) fn reset(&self) { panic!("STUB: not implemented") }

    pub(crate) fn protect(&self, ptr: *mut u8) { panic!("STUB: not implemented") }
}
