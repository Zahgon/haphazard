
#![deny(unsafe_op_in_unsafe_fn)]
#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links, rust_2018_idioms)]
#![allow(dead_code)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod domain;
mod hazard;
mod pointer;
mod record;
mod sync;

fn asymmetric_light_barrier() { panic!("STUB: not implemented") }

enum HeavyBarrierKind {
    Normal,
    Expedited,
}

fn asymmetric_heavy_barrier(_: HeavyBarrierKind) { panic!("STUB: not implemented") }

pub mod raw {
    pub use crate::domain::Domain;
    
    pub mod families {
        pub use crate::domain::Global;
    }
    pub use crate::hazard::HazardPointer;
    pub use crate::pointer::{Pointer, Reclaim};
}

use core::marker::PhantomData;
use core::ops::Deref;
use core::ops::DerefMut;
use core::ptr::NonNull;
use core::sync::atomic::Ordering;

pub use domain::Domain;
pub use domain::Global;
pub use domain::Singleton;
pub use hazard::{HazardPointer, HazardPointerArray};

#[repr(transparent)]
pub struct AtomicPtr<T, F = domain::Global, P = alloc::boxed::Box<T>>(
    crate::sync::atomic::AtomicPtr<T>,
    PhantomData<(F, *mut P)>,
);

unsafe impl<T, F, P> Send for AtomicPtr<T, F, P> {}

unsafe impl<T, F, P> Sync for AtomicPtr<T, F, P> {}

impl<T, F, P> core::fmt::Debug for AtomicPtr<T, F, P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl<T, F, P> From<P> for AtomicPtr<T, F, P>
where
    P: raw::Pointer<T>,
{
    fn from(p: P) -> Self { panic!("STUB: not implemented") }
}

impl<T, F, P> AtomicPtr<T, F, P> {
    
    pub unsafe fn new(p: *mut T) -> Self { panic!("STUB: not implemented") }

    pub unsafe fn as_std(&self) -> &crate::sync::atomic::AtomicPtr<T> { panic!("STUB: not implemented") }

    pub unsafe fn as_std_mut(&mut self) -> &mut crate::sync::atomic::AtomicPtr<T> { panic!("STUB: not implemented") }
}

#[repr(transparent)]
pub struct Replaced<T, F, P> {
    ptr: NonNull<T>,
    _family: PhantomData<F>,
    _holder: PhantomData<P>,
}

impl<T, F, P> Clone for Replaced<T, F, P> {
    fn clone(&self) -> Self { panic!("STUB: not implemented") }
}
impl<T, F, P> Copy for Replaced<T, F, P> {}

impl<T, F, P> Deref for Replaced<T, F, P> {
    type Target = NonNull<T>;
    fn deref(&self) -> &Self::Target { panic!("STUB: not implemented") }
}
impl<T, F, P> DerefMut for Replaced<T, F, P> {
    fn deref_mut(&mut self) -> &mut Self::Target { panic!("STUB: not implemented") }
}

impl<T, F, P> AsRef<NonNull<T>> for Replaced<T, F, P> {
    fn as_ref(&self) -> &NonNull<T> { panic!("STUB: not implemented") }
}

impl<T, F, P> Replaced<T, F, P> {
    
    pub fn into_inner(self) -> NonNull<T> { panic!("STUB: not implemented") }
}

impl<T, F, P> core::fmt::Debug for Replaced<T, F, P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result { panic!("STUB: not implemented") }
}

impl<T, P> Replaced<T, raw::families::Global, P>
where
    P: raw::Pointer<T>,
{
    
    pub unsafe fn retire(self) -> usize
    where
        T: Send,
    { panic!("STUB: not implemented") }
}

impl<T, F, P> Replaced<T, F, P>
where
    P: raw::Pointer<T>,
{
    
    pub unsafe fn retire_in(self, domain: &Domain<F>) -> usize
    where
        T: Send,
    { panic!("STUB: not implemented") }
}

impl<T, F, P> AtomicPtr<T, F, P>
where
    F: Singleton,
{
    
    pub fn safe_load<'hp, 'd>(&'_ self, hp: &'hp mut HazardPointer<'d, F>) -> Option<&'hp T>
    where
        T: Sync + 'hp,
        F: 'static,
    { panic!("STUB: not implemented") }
}

impl<T, F, P> AtomicPtr<T, F, P> {
    
    pub unsafe fn load<'hp, 'd>(&'_ self, hp: &'hp mut HazardPointer<'d, F>) -> Option<&'hp T>
    where
        T: Sync + 'hp,
        F: 'static,
    { panic!("STUB: not implemented") }

    #[cfg(not(loom))]
    pub unsafe fn get_mut(&mut self) -> &mut *mut T { panic!("STUB: not implemented") }

    pub fn into_inner(self) -> *mut T { panic!("STUB: not implemented") }
}

impl<T, P> AtomicPtr<T, raw::families::Global, P>
where
    P: raw::Pointer<T>,
{
    
    pub unsafe fn retire(self) -> usize
    where
        T: Send,
    { panic!("STUB: not implemented") }
}

impl<T, F, P> AtomicPtr<T, F, P>
where
    P: raw::Pointer<T>,
{
    
    pub unsafe fn retire_in(self, domain: &Domain<F>) -> usize
    where
        T: Send,
    { panic!("STUB: not implemented") }

    pub fn store(&self, p: P) { panic!("STUB: not implemented") }

    pub fn swap(&self, p: P) -> Option<Replaced<T, F, P>> { panic!("STUB: not implemented") }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub fn compare_exchange(
        &self,
        current: *mut T,
        new: P,
    ) -> Result<Option<Replaced<T, F, P>>, P> { panic!("STUB: not implemented") }

    #[allow(clippy::not_unsafe_ptr_arg_deref)]
    pub fn compare_exchange_weak(
        &self,
        current: *mut T,
        new: P,
    ) -> Result<Option<Replaced<T, F, P>>, P> { panic!("STUB: not implemented") }
}

impl<T, F, P> AtomicPtr<T, F, P> {
    
    pub fn load_ptr(&self) -> *mut T { panic!("STUB: not implemented") }

    pub unsafe fn store_ptr(&self, ptr: *mut T) { panic!("STUB: not implemented") }

    pub unsafe fn swap_ptr(&self, ptr: *mut T) -> Option<Replaced<T, F, P>> { panic!("STUB: not implemented") }

    pub unsafe fn compare_exchange_ptr(
        &self,
        current: *mut T,
        new: *mut T,
    ) -> Result<Option<Replaced<T, F, P>>, *mut T> { panic!("STUB: not implemented") }

    pub unsafe fn compare_exchange_weak_ptr(
        &self,
        current: *mut T,
        new: *mut T,
    ) -> Result<Option<Replaced<T, F, P>>, *mut T> { panic!("STUB: not implemented") }
}
