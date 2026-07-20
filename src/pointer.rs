use alloc::boxed::Box;

pub trait Reclaim {}
impl<T> Reclaim for T {}

pub unsafe trait Pointer<T>
where
    Self: Sized + core::ops::Deref<Target = T>,
{
    
    fn into_raw(self) -> *mut T;

    #[allow(clippy::missing_safety_doc)]
    unsafe fn from_raw(ptr: *mut T) -> Self;
}

unsafe impl<T> Pointer<T> for Box<T> {
    fn into_raw(self) -> *mut T { panic!("STUB: not implemented") }

    unsafe fn from_raw(ptr: *mut T) -> Self { panic!("STUB: not implemented") }
}
