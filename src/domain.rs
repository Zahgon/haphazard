use crate::raw::{Pointer, Reclaim};
use crate::record::HazPtrRecord;
use crate::sync::atomic::{AtomicIsize, AtomicPtr, AtomicUsize};
use alloc::boxed::Box;
use alloc::collections::BTreeSet;
use core::marker::PhantomData;
use core::sync::atomic::Ordering;

#[cfg(doc)]
use crate::*;

#[cfg(all(feature = "std", target_pointer_width = "64", not(loom)))]
const SYNC_TIME_PERIOD: u64 = std::time::Duration::from_nanos(2000000000).as_nanos() as u64;
#[cfg(all(feature = "std", target_pointer_width = "64", not(loom)))]
use crate::sync::atomic::AtomicU64;

#[cfg(loom)]
const RCOUNT_THRESHOLD: isize = 5;
#[cfg(not(loom))]
const RCOUNT_THRESHOLD: isize = 1000;
const HCOUNT_MULTIPLIER: isize = 2;
#[cfg(loom)]
const NUM_SHARDS: usize = 2;
#[cfg(not(loom))]
const NUM_SHARDS: usize = 8;
const IGNORED_LOW_BITS: u8 = 8;
const SHARD_MASK: usize = NUM_SHARDS - 1;
const LOCK_BIT: usize = 1;

#[non_exhaustive]
pub struct Global;
impl Global {
    const fn new() -> Self {
        Global
    }
}

pub unsafe trait Singleton {}

unsafe impl Singleton for Global {}

#[cfg(not(loom))]
static SHARED_DOMAIN: Domain<Global> = Domain::new(&Global::new());

#[cfg(loom)]
loom::lazy_static! {
    static ref SHARED_DOMAIN: Domain<Global> = Domain::new(&Global::new());
    static ref SHARD: loom::sync::atomic::AtomicUsize = loom::sync::atomic::AtomicUsize::new(0);
}

trait WithMut<T> {
    fn with_mut<R>(&mut self, f: impl FnOnce(&mut *mut T) -> R) -> R;
}
impl<T> WithMut<T> for core::sync::atomic::AtomicPtr<T> {
    fn with_mut<R>(&mut self, f: impl FnOnce(&mut *mut T) -> R) -> R { panic!("STUB: not implemented") }
}

pub struct Domain<F> {
    hazptrs: HazPtrRecords,
    untagged: [RetiredList; NUM_SHARDS],
    family: PhantomData<F>,
    #[cfg(all(feature = "std", target_pointer_width = "64", not(loom)))]
    due_time: AtomicU64,
    nbulk_reclaims: AtomicUsize,
    count: AtomicIsize,
    shutdown: bool,
}

#[cfg(miri)]
extern "Rust" {
    fn miri_static_root(ptr: *const u8);
}

impl Domain<Global> {
    
    pub fn global() -> &'static Self { panic!("STUB: not implemented") }
}

#[macro_export]
macro_rules! unique_domain {
    () => {{
        fn create_domain() -> Domain<impl Singleton> {
            use ::core::sync::atomic::{AtomicBool, Ordering};
            struct UniqueFamily;
            
            unsafe impl Singleton for UniqueFamily {}
            static USED: AtomicBool = AtomicBool::new(false);
            if USED.compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                Domain::new(&UniqueFamily)
            } else {
                panic!("`unique_domain!` macro cannot be executed more than once to maintain the `Singleton` constraints.")
            }
        }
        create_domain()
    }};
}

#[macro_export]
macro_rules! static_unique_domain {
    ($v:vis static $domain:ident: Domain<$family:ident>) => {
        #[allow(non_snake_case)]
        mod $domain {
            pub struct $family {
                _inner: (),
            }
            
            unsafe impl $crate::Singleton for $family {}
            pub static $domain: $crate::Domain<$family> = $crate::Domain::new(&$family {
                _inner: (),
            });
        }
        $v use $domain::$family;
        $v use $domain::$domain;
    };
}

pub fn static_unique_domain_inner_type_is_unnamable() { panic!("STUB: not implemented") }

pub fn static_unique_domain_cannot_retire_pointer_in_different_domain() { panic!("STUB: not implemented") }

macro_rules! new {
    ($($decl:tt)*) => {
        
        pub $($decl)*(_: &'_ F) -> Self {
            
            #[cfg(not(loom))]
            let untagged = {
                
                #[allow(clippy::declare_interior_mutable_const)]
                const RETIRED_LIST: RetiredList = RetiredList::new();
                [RETIRED_LIST; NUM_SHARDS]
            };
            #[cfg(loom)]
            let untagged = {
                [(); NUM_SHARDS].map(|_| RetiredList::new())
            };
            Self {
                hazptrs: HazPtrRecords {
                    head: AtomicPtr::new(core::ptr::null_mut()),
                    head_available: AtomicPtr::new(core::ptr::null_mut()),
                    count: AtomicIsize::new(0),
                },
                untagged,
                count: AtomicIsize::new(0),
                #[cfg(all(feature = "std", target_pointer_width = "64", not(loom)))]
                due_time: AtomicU64::new(0),
                nbulk_reclaims: AtomicUsize::new(0),
                family: PhantomData,
                shutdown: false,
            }
        }
    };
}

impl<F> Domain<F> {
    #[cfg(not(loom))]
    new!(const fn new);
    #[cfg(loom)]
    new!(fn new);

    pub(crate) fn acquire(&self) -> &HazPtrRecord { panic!("STUB: not implemented") }

    pub(crate) fn acquire_many<const N: usize>(&self) -> [&HazPtrRecord; N] { panic!("STUB: not implemented") }

    pub(crate) fn release(&self, rec: &HazPtrRecord) { panic!("STUB: not implemented") }

    pub(crate) fn release_many<const N: usize>(&self, recs: [&HazPtrRecord; N]) { panic!("STUB: not implemented") }

    fn try_acquire_available<const N: usize>(&self) -> (*const HazPtrRecord, usize) { panic!("STUB: not implemented") }

    unsafe fn try_acquire_available_locked<const N: usize>(
        &self,
        head: *const HazPtrRecord,
    ) -> (*const HazPtrRecord, usize) { panic!("STUB: not implemented") }

    fn push_available(&self, head: &HazPtrRecord, tail: &HazPtrRecord) { panic!("STUB: not implemented") }

    pub(crate) fn acquire_new(&self) -> &HazPtrRecord { panic!("STUB: not implemented") }

    pub unsafe fn retire_ptr<T, P>(&self, ptr: *mut T) -> usize
    where
        T: Send,
        P: Pointer<T>,
    { panic!("STUB: not implemented") }

    pub fn eager_reclaim(&self) -> usize { panic!("STUB: not implemented") }

    pub fn cleanup(&self) { panic!("STUB: not implemented") }

    fn push_list(&self, mut retired: Box<Retired>) -> usize { panic!("STUB: not implemented") }

    fn threshold(&self) -> isize { panic!("STUB: not implemented") }

    fn check_count_threshold(&self) -> isize { panic!("STUB: not implemented") }

    #[cfg(all(feature = "std", target_pointer_width = "64", not(loom)))]
    fn check_due_time(&self) -> isize { panic!("STUB: not implemented") }

    fn check_threshold_and_reclaim(&self) -> usize { panic!("STUB: not implemented") }

    fn do_reclamation(&self, mut rcount: isize) -> usize { panic!("STUB: not implemented") }

    fn match_reclaim_untagged(
        &self,
        stolen_heads: [*mut Retired; NUM_SHARDS],
        guarded_ptrs: &BTreeSet<*mut u8>,
    ) -> (usize, bool) { panic!("STUB: not implemented") }

    unsafe fn reclaim_unprotected(&self, mut retired: *mut Retired) { panic!("STUB: not implemented") }

    #[cfg(any(loom, miri))]
    fn now() -> u64 { panic!("STUB: not implemented") }

    #[cfg(all(feature = "std", target_pointer_width = "64", not(loom), not(miri)))]
    fn now() -> u64 { panic!("STUB: not implemented") }

    fn reclaim_all_objects(&mut self) { panic!("STUB: not implemented") }

    unsafe fn reclaim_list_transitive(&self, head: *mut Retired) { panic!("STUB: not implemented") }

    unsafe fn reclaim_unconditional(&self, head: *mut Retired) { panic!("STUB: not implemented") }

    fn wait_for_zero_bulk_reclaims(&self) { panic!("STUB: not implemented") }

    fn free_hazptr_recs(&mut self) { panic!("STUB: not implemented") }

    #[cfg(not(loom))]
    fn calc_shard(input: *mut Retired) -> usize { panic!("STUB: not implemented") }

    #[cfg(loom)]
    fn calc_shard(_input: *mut Retired) -> usize {
        SHARD.fetch_add(1, Ordering::Relaxed) & SHARD_MASK
    }
}

impl<F> Drop for Domain<F> {
    fn drop(&mut self) { panic!("STUB: not implemented") }
}

struct HazPtrRecords {
    head: AtomicPtr<HazPtrRecord>,
    head_available: AtomicPtr<HazPtrRecord>,
    count: AtomicIsize,
}

struct Retired {
    
    ptr: *mut dyn Reclaim,
    
    deleter: unsafe fn(ptr: *mut dyn Reclaim),
    next: AtomicPtr<Retired>,
}

impl Retired {
    
    unsafe fn new<'domain, F>(
        _: &'domain Domain<F>,
        ptr: *mut (dyn Reclaim + 'domain),
        deleter: unsafe fn(ptr: *mut dyn Reclaim),
    ) -> Self { panic!("STUB: not implemented") }
}

struct RetiredList {
    head: AtomicPtr<Retired>,
}

impl RetiredList {
    
    #[cfg(not(loom))]
    const fn new() -> Self {
        Self {
            head: AtomicPtr::new(core::ptr::null_mut()),
        }
    }
    #[cfg(loom)]
    fn new() -> Self {
        Self {
            head: AtomicPtr::new(core::ptr::null_mut()),
        }
    }

    unsafe fn push(&self, sublist_head: *mut Retired, sublist_tail: *mut Retired) { panic!("STUB: not implemented") }

    fn pop_all(&self) -> *mut Retired { panic!("STUB: not implemented") }

    fn is_empty(&self) -> bool { panic!("STUB: not implemented") }
}

fn with_lock_bit(ptr: *mut HazPtrRecord) -> *mut HazPtrRecord { panic!("STUB: not implemented") }
fn without_lock_bit(ptr: *mut HazPtrRecord) -> *mut HazPtrRecord { panic!("STUB: not implemented") }
fn int_to_ptr_with_provenance<T>(addr: usize, prov: *mut T) -> *mut T { panic!("STUB: not implemented") }

#[cfg(doctest)]
struct CannotConfuseGlobalWriter;

#[cfg(doctest)]
struct CannotConfuseGlobalReader;

#[cfg(doctest)]
struct CannotConfuseAcrossFamilies;

#[cfg(doctest)]
struct CannotNameInnerType;

#[cfg(test)]
mod tests {
    use super::Domain;
    use core::{ptr::null_mut, sync::atomic::Ordering};

    #[test]
    fn create_multiple_unique_domains() {
        use crate::Singleton;
        let domain_1 = unique_domain!();
        let domain_2 = unique_domain!();
    }

    #[test]
    fn acquire_many_skips_used_nodes() {
        let domain = Domain::new(&());
        let rec1 = domain.acquire();
        let rec2 = domain.acquire();
        let rec3 = domain.acquire();

        assert_eq!(
            rec3.next.load(Ordering::Relaxed),
            rec2 as *const _ as *mut _
        );
        assert_eq!(
            rec2.next.load(Ordering::Relaxed),
            rec1 as *const _ as *mut _
        );
        assert_eq!(rec1.next.load(Ordering::Relaxed), core::ptr::null_mut());
        domain.release(rec1);
        domain.release(rec3);
        let _ = rec1;
        let _ = rec3;

        let [one, two, three] = domain.acquire_many();

        assert_eq!(
            one.available_next.load(Ordering::Relaxed),
            two as *const _ as *mut _
        );
        assert_eq!(
            two.available_next.load(Ordering::Relaxed),
            three as *const _ as *mut _
        );
        assert_eq!(
            three.available_next.load(Ordering::Relaxed),
            core::ptr::null_mut(),
        );

        assert_eq!(
            three.next.load(Ordering::Relaxed),
            one as *const _ as *mut _
        );
        assert_eq!(one.next.load(Ordering::Relaxed), rec2 as *const _ as *mut _);
        assert_eq!(rec2.next.load(Ordering::Relaxed), two as *const _ as *mut _);
    }

    #[test]
    fn acquire_many_orders_nodes_between_acquires() {
        let domain = Domain::new(&());
        let rec1 = domain.acquire();
        let rec2 = domain.acquire();

        assert_eq!(
            rec2.next.load(Ordering::Relaxed),
            rec1 as *const _ as *mut _
        );
        domain.release(rec2);
        let _ = rec2;

        let [one, two] = domain.acquire_many();

        assert_eq!(
            one.available_next.load(Ordering::Relaxed),
            two as *const _ as *mut _
        );
        assert_eq!(
            two.available_next.load(Ordering::Relaxed),
            core::ptr::null_mut(),
        );

        assert_eq!(two.next.load(Ordering::Relaxed), one as *const _ as *mut _);
        assert_eq!(one.next.load(Ordering::Relaxed), rec1 as *const _ as *mut _);
    }

    #[test]
    fn acquire_many_properly_orders_reused_nodes() {
        let domain = Domain::new(&());
        let rec1 = domain.acquire();
        let rec2 = domain.acquire();
        let rec3 = domain.acquire();

        assert_eq!(rec1.next.load(Ordering::Relaxed), core::ptr::null_mut(),);
        assert_eq!(
            rec2.next.load(Ordering::Relaxed),
            rec1 as *const _ as *mut _
        );
        assert_eq!(
            rec3.next.load(Ordering::Relaxed),
            rec2 as *const _ as *mut _
        );

        domain.release(rec1);
        
        domain.release(rec2);
        
        domain.release(rec3);
        let _ = rec1;
        let _ = rec2;
        let _ = rec3;

        let [one, two, three, four, five] = domain.acquire_many();

        assert_eq!(
            one.available_next.load(Ordering::Relaxed),
            two as *const _ as *mut _
        );
        assert_eq!(
            two.available_next.load(Ordering::Relaxed),
            three as *const _ as *mut _
        );
        assert_eq!(
            three.available_next.load(Ordering::Relaxed),
            four as *const _ as *mut _
        );
        assert_eq!(
            four.available_next.load(Ordering::Relaxed),
            five as *const _ as *mut _
        );
        assert_eq!(
            five.available_next.load(Ordering::Relaxed),
            core::ptr::null_mut(),
        );

        assert_eq!(
            five.next.load(Ordering::Relaxed),
            four as *const _ as *mut _
        );
        assert_eq!(four.next.load(Ordering::Relaxed), one as *const _ as *mut _);
        assert_eq!(one.next.load(Ordering::Relaxed), two as *const _ as *mut _);
        assert_eq!(
            two.next.load(Ordering::Relaxed),
            three as *const _ as *mut _
        );
        assert_eq!(three.next.load(Ordering::Relaxed), null_mut());
    }
}
