use crate::sync::atomic::AtomicPtr;
use crate::{record::HazPtrRecord, Domain};
use core::marker::PhantomData;
use core::mem::{ManuallyDrop, MaybeUninit};
use core::ptr::NonNull;
use core::sync::atomic::Ordering;

#[cfg(doc)]
use crate::*;

pub struct HazardPointer<'domain, F = crate::Global> {
    hazard: &'domain HazPtrRecord,
    pub(crate) domain: &'domain Domain<F>,
}

impl Default for HazardPointer<'static, crate::Global> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl HazardPointer<'static, crate::Global> {
    
    pub fn new() -> Self { panic!("STUB: not implemented") }

    pub fn many<const N: usize>() -> HazardPointerArray<'static, crate::Global, N> { panic!("STUB: not implemented") }
}

impl<'domain, F> HazardPointer<'domain, F> {
    
    pub fn new_in_domain(domain: &'domain Domain<F>) -> Self { panic!("STUB: not implemented") }

    pub fn many_in_domain<const N: usize>(
        domain: &'domain Domain<F>,
    ) -> HazardPointerArray<'domain, F, N> { panic!("STUB: not implemented") }

    pub unsafe fn protect<'l, T>(&'l mut self, src: &'_ AtomicPtr<T>) -> Option<&'l T>
    where
        T: Sync,
        F: 'static,
    { panic!("STUB: not implemented") }

    pub fn protect_ptr<'l, T>(
        &'l mut self,
        src: &'_ AtomicPtr<T>,
    ) -> Option<(NonNull<T>, PhantomData<&'l T>)>
    where
        F: 'static,
    { panic!("STUB: not implemented") }

    pub unsafe fn try_protect<'l, T>(
        &'l mut self,
        ptr: *mut T,
        src: &'_ AtomicPtr<T>,
    ) -> Result<Option<&'l T>, *mut T>
    where
        T: Sync,
        F: 'static,
    { panic!("STUB: not implemented") }

    #[allow(clippy::type_complexity)]
    pub fn try_protect_ptr<'l, T>(
        &'l mut self,
        ptr: *mut T,
        src: &'_ AtomicPtr<T>,
    ) -> Result<Option<(NonNull<T>, PhantomData<&'l T>)>, *mut T>
    where
        F: 'static,
    { panic!("STUB: not implemented") }

    pub fn reset_protection(&mut self) { panic!("STUB: not implemented") }

    pub fn protect_raw<T>(&mut self, ptr: *mut T)
    where
        F: 'static,
    { panic!("STUB: not implemented") }
}

impl<F> Drop for HazardPointer<'_, F> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

pub struct HazardPointerArray<'domain, F, const N: usize> {
    
    haz_ptrs: [ManuallyDrop<HazardPointer<'domain, F>>; N],
}

impl<const N: usize> Default for HazardPointerArray<'static, crate::Global, N> {
    fn default() -> Self { panic!("STUB: not implemented") }
}

impl<'domain, F, const N: usize> HazardPointerArray<'domain, F, N> {
    
    pub fn as_refs<'array>(&'array mut self) -> [&'array mut HazardPointer<'domain, F>; N] { panic!("STUB: not implemented") }

    pub unsafe fn protect_all<'l, T>(
        &'l mut self,
        mut sources: [&'_ AtomicPtr<T>; N],
    ) -> [Option<&'l T>; N]
    where
        T: Sync,
        F: 'static,
    { panic!("STUB: not implemented") }

    pub fn reset_protection(&mut self) { panic!("STUB: not implemented") }
}

impl<F, const N: usize> Drop for HazardPointerArray<'_, F, N> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}
