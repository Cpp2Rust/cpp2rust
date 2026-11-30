extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut copyCount_0: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct HasConstexprCtor {
    pub m: i32,
}
impl HasConstexprCtor {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) = 0;
    }
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.m).write(v);
    }
}
impl CopyConstructibleUnsafe for HasConstexprCtor {
    unsafe fn copy_constructor(&mut self, o: *const HasConstexprCtor) {
        (&raw mut self.m).write((*o).m);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for HasConstexprCtor {
    unsafe fn copy_assign(&mut self, _a0: *const HasConstexprCtor) -> *mut HasConstexprCtor {
        self.m = (*_a0).m;
        return &mut (*(self as *mut HasConstexprCtor));
    }
}
impl Clone for HasConstexprCtor {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const HasConstexprCtor);
            __v
        }
    }
}
pub static mut ctorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copyCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut useCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct LifetimeTracked {
    pub uses: i32,
}
impl LifetimeTracked {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) = {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) = {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)) = {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) = 0;
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4))
                };
                (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3))
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2))
        };
    }
    pub unsafe fn construct(&mut self) {
        (&raw mut self.uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)).prefix_inc();
    }
    pub unsafe fn use_(&self) {
        (*(&raw const self.uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for LifetimeTracked {
    unsafe fn copy_constructor(&mut self, _a0: *const LifetimeTracked) {
        (&raw mut self.uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)).prefix_inc();
    }
}
impl DestructibleUnsafe for LifetimeTracked {
    unsafe fn destroy(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for LifetimeTracked {
    unsafe fn copy_assign(&mut self, _a0: *const LifetimeTracked) -> *mut LifetimeTracked {
        self.uses = (*_a0).uses;
        return &mut (*(self as *mut LifetimeTracked));
    }
}
impl Clone for LifetimeTracked {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(&mut __v, self as *const LifetimeTracked);
            __v
        }
    }
}
impl Default for LifetimeTracked {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                LifetimeTracked::construct(&mut __v);
                __v
            }
        }
    }
}
pub unsafe fn test_5() {
    (unsafe { HasConstexprCtor::reset() });
    let arr: [HasConstexprCtor; 2] = [
        {
            let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
            HasConstexprCtor::construct(&mut __v, { 3 });
            __v
        },
        {
            let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
            HasConstexprCtor::construct(&mut __v, { 4 });
            __v
        },
    ];
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return [
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    HasConstexprCtor::construct(&mut __v, { 3 });
                    __v
                },
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    HasConstexprCtor::construct(&mut __v, { 4 });
                    __v
                },
            ][(1) as usize]
                .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((unsafe { f.call() }) == (4)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub unsafe fn test_6() {
    (unsafe { HasConstexprCtor::reset() });
    let k: HasConstexprCtor = {
        let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
        HasConstexprCtor::construct(&mut __v, { 5 });
        __v
    };
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return {
                let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                HasConstexprCtor::construct(&mut __v, { 5 });
                __v
            }
            .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((unsafe { f.call() }) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub unsafe fn test_7() {
    (unsafe { HasConstexprCtor::reset() });
    let k1: HasConstexprCtor = {
        let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
        HasConstexprCtor::construct(&mut __v, { 7 });
        __v
    };
    let k2: HasConstexprCtor = {
        let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
        HasConstexprCtor::construct(&mut __v, { 9 });
        __v
    };
    let mut f: FnPtr<fn(bool) -> i32> = FnPtr::<fn(bool) -> i32>::new(|mut b: bool| -> i32 {
        unsafe {
            return (if b {
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    HasConstexprCtor::construct(&mut __v, { 7 });
                    __v
                }
            } else {
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    HasConstexprCtor::construct(&mut __v, { 9 });
                    __v
                }
            })
            .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((unsafe { f.call(true,) }) == (7)));
    assert!(((unsafe { f.call(false,) }) == (9)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub static mut left_8: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn test_9() {
    (unsafe { HasConstexprCtor::reset() });
    let k: HasConstexprCtor = {
        let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
        HasConstexprCtor::construct(&mut __v, { 5 });
        __v
    };
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)).prefix_inc();
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    HasConstexprCtor::construct(&mut __v, { 5 });
                    __v
                }
            }
            .m;
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)) == (0)));
    assert!(((unsafe { f.call() }) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (0)));
}
pub static mut derived_calls_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe trait p4_1_pure_virtual_without_definition_HasPureVirtual {
    unsafe fn f(&mut self);
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct p4_1_pure_virtual_without_definition_OverridesPureVirtual {}
pub unsafe fn test_11() {
    let mut d: p4_1_pure_virtual_without_definition_OverridesPureVirtual =
        <p4_1_pure_virtual_without_definition_OverridesPureVirtual>::default();
    let mut p: *mut dyn p4_1_pure_virtual_without_definition_HasPureVirtual =
        (&mut d as *mut p4_1_pure_virtual_without_definition_OverridesPureVirtual);
    (unsafe { (*p).f() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)) == (1)));
}
pub static mut global_12: std::cell::LazyCell<LifetimeTracked> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static = {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                LifetimeTracked::construct(&mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(
                    &mut *&raw mut global_12,
                ))
            });
            __static
        }
    });
pub unsafe fn test_13() {
    (unsafe { LifetimeTracked::reset() });
    let r: *mut LifetimeTracked = &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut global_12));
    let mut f: FnPtr<fn()> = FnPtr::<fn()>::new(|| unsafe {
        (unsafe {
            LifetimeTracked::use_(&(*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)))
        });
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    (unsafe { f.call() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!((((*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)).uses) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
}
pub unsafe fn test_14() {
    (unsafe { LifetimeTracked::reset() });
    let mut t: LifetimeTracked = {
        let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
        LifetimeTracked::construct(&mut __v);
        __v
    };
    let _dtor_t = std::mem::DropGuard::new(&raw mut t, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let r: *mut LifetimeTracked = &mut t;
    let mut f: FnPtr<fn()> = lambda_unsafe!(
        {
            let r: LifetimeTracked = {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { r });
                __v
            };
        },
        || {
            (unsafe { LifetimeTracked::use_(&r) });
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    (unsafe { f.call() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (1)));
    assert!(((t.uses) == (0)));
}
pub unsafe fn test_15() {
    let n: i32 = 5;
    let mut f: FnPtr<fn() -> *const i32> = lambda_unsafe!(
        {
            let n: i32 = n;
        },
        || -> *const i32 {
            return (&n as *const i32);
        }
    );
    assert!(((unsafe { f.call() }) != (&n as *const i32)));
    assert!(((*(unsafe { f.call() })) == (5)));
}
pub unsafe fn test_16() {
    (unsafe { HasConstexprCtor::reset() });
    let k: HasConstexprCtor = {
        let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
        HasConstexprCtor::construct(&mut __v, { 5 });
        __v
    };
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let k: HasConstexprCtor = {
                let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { &k });
                __v
            };
        },
        || -> i32 {
            let mut c: HasConstexprCtor = {
                let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { &k });
                __v
            };
            return c.m;
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (1)));
    assert!(((unsafe { f.call() }) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) == (2)));
}
pub unsafe fn test_17() {
    let n: i32 = 5;
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return 5;
        }
    });
    assert!(((unsafe { f.call() }) == (5)));
}
pub static mut copies_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    DestructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[cpp_from(i32, construct, value)]
pub struct p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub value: i32,
    pub scratch: i32,
}
impl p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub unsafe fn construct(&mut self, mut v: i32) {
        (&raw mut self.value).write(v);
        (&raw mut self.scratch).write(0);
    }
}
impl CopyConstructibleUnsafe for p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    unsafe fn copy_constructor(
        &mut self,
        o: *const p5_2_mutable_subobject_is_odr_used_HasMutableMember,
    ) {
        (&raw mut self.value).write((*o).value);
        (&raw mut self.scratch).write((*o).scratch);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)).prefix_inc();
    }
}
impl CopyAssignableUnsafe for p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    unsafe fn copy_assign(
        &mut self,
        _a0: *const p5_2_mutable_subobject_is_odr_used_HasMutableMember,
    ) -> *mut p5_2_mutable_subobject_is_odr_used_HasMutableMember {
        self.value = (*_a0).value;
        self.scratch = (*_a0).scratch;
        return &mut (*(self as *mut p5_2_mutable_subobject_is_odr_used_HasMutableMember));
    }
}
impl Clone for p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    fn clone(&self) -> Self {
        unsafe {
            let mut __v: p5_2_mutable_subobject_is_odr_used_HasMutableMember =
                <p5_2_mutable_subobject_is_odr_used_HasMutableMember>::zero_init();
            CopyConstructibleUnsafe::copy_constructor(
                &mut __v,
                self as *const p5_2_mutable_subobject_is_odr_used_HasMutableMember,
            );
            __v
        }
    }
}
pub unsafe fn test_19() {
    let k: p5_2_mutable_subobject_is_odr_used_HasMutableMember = {
        let mut __v: p5_2_mutable_subobject_is_odr_used_HasMutableMember =
            <p5_2_mutable_subobject_is_odr_used_HasMutableMember>::zero_init();
        p5_2_mutable_subobject_is_odr_used_HasMutableMember::construct(&mut __v, { 5 });
        __v
    };
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let k: p5_2_mutable_subobject_is_odr_used_HasMutableMember = {
                let mut __v: p5_2_mutable_subobject_is_odr_used_HasMutableMember =
                    <p5_2_mutable_subobject_is_odr_used_HasMutableMember>::zero_init();
                CopyConstructibleUnsafe::copy_constructor(&mut __v, { &k });
                __v
            };
        },
        || -> i32 {
            return k.value;
        }
    );
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (1)));
    assert!(((unsafe { f.call() }) == (5)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)) == (1)));
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    pub a: LifetimeTracked,
    pub b: LifetimeTracked,
}
impl DestructibleUnsafe for p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    unsafe fn destroy(&mut self) {
        DestructibleUnsafe::destroy(&mut self.b);
        DestructibleUnsafe::destroy(&mut self.a);
    }
}
impl CopyAssignableUnsafe for p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    unsafe fn copy_assign(
        &mut self,
        _a0: *const p6_unevaluated_binding_needs_no_capture_HasTwoMembers,
    ) -> *mut p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
        (unsafe {
            let _arg0: *const LifetimeTracked = &(*_a0).a;
            CopyAssignableUnsafe::copy_assign(&mut self.a, _arg0)
        });
        (unsafe {
            let _arg0: *const LifetimeTracked = &(*_a0).b;
            CopyAssignableUnsafe::copy_assign(&mut self.b, _arg0)
        });
        return &mut (*(self as *mut p6_unevaluated_binding_needs_no_capture_HasTwoMembers));
    }
}
pub unsafe fn test_20() {
    (unsafe { LifetimeTracked::reset() });
    let mut p: p6_unevaluated_binding_needs_no_capture_HasTwoMembers =
        p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
            a: {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                LifetimeTracked::construct(&mut __v);
                __v
            },
            b: {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                LifetimeTracked::construct(&mut __v);
                __v
            },
        };
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let __decomp_21: *mut p6_unevaluated_binding_needs_no_capture_HasTwoMembers = &mut p;
    let mut f: FnPtr<fn() -> usize> = FnPtr::<fn() -> usize>::new(|| -> usize {
        unsafe {
            return ::std::mem::size_of::<LifetimeTracked>();
        }
    });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((unsafe { f.call() }) == (::std::mem::size_of::<LifetimeTracked>())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct p7_member_access_captures_this_HasMemberUsedInLambda {
    pub x: LifetimeTracked,
    pub n: i32,
}
impl p7_member_access_captures_this_HasMemberUsedInLambda {
    pub unsafe fn makeLambda(&mut self) -> FnPtr<fn() -> i32> {
        return lambda_unsafe!(
            {
                let this_: *mut p7_member_access_captures_this_HasMemberUsedInLambda =
                    (self as *mut p7_member_access_captures_this_HasMemberUsedInLambda);
            },
            || -> i32 {
                (unsafe { LifetimeTracked::use_(&(*this_).x) });
                return (*this_).n;
            }
        );
    }
}
impl DestructibleUnsafe for p7_member_access_captures_this_HasMemberUsedInLambda {
    unsafe fn destroy(&mut self) {
        DestructibleUnsafe::destroy(&mut self.x);
    }
}
impl CopyAssignableUnsafe for p7_member_access_captures_this_HasMemberUsedInLambda {
    unsafe fn copy_assign(
        &mut self,
        _a0: *const p7_member_access_captures_this_HasMemberUsedInLambda,
    ) -> *mut p7_member_access_captures_this_HasMemberUsedInLambda {
        (unsafe {
            let _arg0: *const LifetimeTracked = &(*_a0).x;
            CopyAssignableUnsafe::copy_assign(&mut self.x, _arg0)
        });
        self.n = (*_a0).n;
        return &mut (*(self as *mut p7_member_access_captures_this_HasMemberUsedInLambda));
    }
}
impl Default for p7_member_access_captures_this_HasMemberUsedInLambda {
    fn default() -> Self {
        unsafe {
            p7_member_access_captures_this_HasMemberUsedInLambda {
                x: <LifetimeTracked>::default(),
                n: 1,
            }
        }
    }
}
pub unsafe fn test_22() {
    (unsafe { LifetimeTracked::reset() });
    let mut c: p7_member_access_captures_this_HasMemberUsedInLambda =
        <p7_member_access_captures_this_HasMemberUsedInLambda>::default();
    let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut f: FnPtr<fn() -> i32> =
        (unsafe { p7_member_access_captures_this_HasMemberUsedInLambda::makeLambda(&mut c) });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((unsafe { f.call() }) == (1)));
    assert!(((c.x.uses) == (1)));
    c.n = 10;
    assert!(((unsafe { f.call() }) == (10)));
    assert!(((c.x.uses) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
pub struct p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub x: LifetimeTracked,
}
impl p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub unsafe fn sizer(&mut self) -> FnPtr<fn() -> usize> {
        return FnPtr::<fn() -> usize>::new(|| -> usize {
            unsafe {
                return ::std::mem::size_of::<LifetimeTracked>();
            }
        });
    }
}
impl DestructibleUnsafe for p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    unsafe fn destroy(&mut self) {
        DestructibleUnsafe::destroy(&mut self.x);
    }
}
impl CopyAssignableUnsafe for p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    unsafe fn copy_assign(
        &mut self,
        _a0: *const p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda,
    ) -> *mut p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
        (unsafe {
            let _arg0: *const LifetimeTracked = &(*_a0).x;
            CopyAssignableUnsafe::copy_assign(&mut self.x, _arg0)
        });
        return &mut (*(self as *mut p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda));
    }
}
pub unsafe fn test_23() {
    (unsafe { LifetimeTracked::reset() });
    let mut c: p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda =
        <p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda>::default();
    let _dtor_c = std::mem::DropGuard::new(&raw mut c, |__p| unsafe {
        DestructibleUnsafe::destroy(&mut *__p)
    });
    let mut f: FnPtr<fn() -> usize> =
        (unsafe { p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda::sizer(&mut c) });
    assert!(((unsafe { f.call() }) == (::std::mem::size_of::<LifetimeTracked>())));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut noisy_calls_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn noisy_25() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)).prefix_inc();
    return 1;
}
pub unsafe fn test_26() {
    (unsafe { LifetimeTracked::reset() });
    assert!(
        ((::std::mem::size_of::<LifetimeTracked>()) == (::std::mem::size_of::<LifetimeTracked>()))
    );
    assert!(((::std::mem::size_of::<i32>()) == (::std::mem::size_of::<i32>())));
    assert!(!(false));
    assert!(!(false));
    let mut n: i32 = 3;
    assert!(((n) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((unsafe { noisy_25() }) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut noisy_calls_24)) == (1)));
}
pub static mut t_ctors_27: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct p9_destructor_not_potentially_invoked_HasUndefinedDestructor {}
impl p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    pub unsafe fn construct(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)).prefix_inc();
    }
}
impl Default for p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_destructor_not_potentially_invoked_HasUndefinedDestructor =
                    <p9_destructor_not_potentially_invoked_HasUndefinedDestructor>::zero_init();
                p9_destructor_not_potentially_invoked_HasUndefinedDestructor::construct(&mut __v);
                __v
            }
        }
    }
}
pub unsafe fn test_28() {
    let mut p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor =
        (Box::leak(Box::new({
            let mut __v: p9_destructor_not_potentially_invoked_HasUndefinedDestructor =
                <p9_destructor_not_potentially_invoked_HasUndefinedDestructor>::zero_init();
            p9_destructor_not_potentially_invoked_HasUndefinedDestructor::construct(&mut __v);
            __v
        })) as *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor);
    assert!(!((p).is_null()));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)) == (1)));
}
pub static mut ctor_calls_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe)]
pub struct p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub value: i32,
}
impl p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub unsafe fn construct(&mut self) {
        (&raw mut self.value).write(3);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)).prefix_inc();
    }
}
impl Default for p9_unused_copy_constructor_HasUndefinedCopyCtor {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_unused_copy_constructor_HasUndefinedCopyCtor =
                    <p9_unused_copy_constructor_HasUndefinedCopyCtor>::zero_init();
                p9_unused_copy_constructor_HasUndefinedCopyCtor::construct(&mut __v);
                __v
            }
        }
    }
}
pub unsafe fn read_30(object: *const p9_unused_copy_constructor_HasUndefinedCopyCtor) -> i32 {
    return (*object).value;
}
pub unsafe fn test_31() {
    let mut a: p9_unused_copy_constructor_HasUndefinedCopyCtor = {
        let mut __v: p9_unused_copy_constructor_HasUndefinedCopyCtor =
            <p9_unused_copy_constructor_HasUndefinedCopyCtor>::zero_init();
        p9_unused_copy_constructor_HasUndefinedCopyCtor::construct(&mut __v);
        __v
    };
    assert!(((unsafe { read_30(&a,) }) == (3)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)) == (1)));
}
pub static mut m_ctors_32: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
pub struct p9_unused_implicit_assignment_HasUndefinedCopyAssignment {}
impl p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    pub unsafe fn construct(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)).prefix_inc();
    }
}
impl Default for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_unused_implicit_assignment_HasUndefinedCopyAssignment =
                    <p9_unused_implicit_assignment_HasUndefinedCopyAssignment>::zero_init();
                p9_unused_implicit_assignment_HasUndefinedCopyAssignment::construct(&mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment {
    pub m: p9_unused_implicit_assignment_HasUndefinedCopyAssignment,
}
pub unsafe fn test_33() {
    let mut a: p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment =
        <p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment>::default();
    let mut b: p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment =
        <p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment>::default();
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)) == (2)));
}
pub static mut else_runs_34: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_35() {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34)).prefix_inc();
    }
}
pub unsafe fn test_36() {
    (unsafe { LifetimeTracked::reset() });
    (unsafe { g_35() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_34)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut else_runs_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_38(mut _a0: i32) {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)).prefix_inc();
    }
}
pub unsafe fn g_39(mut _a0: libc::c_char) {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)).prefix_inc();
    }
}
pub unsafe fn test_40() {
    (unsafe { LifetimeTracked::reset() });
    (unsafe { g_38(1) });
    (unsafe { g_39(('c' as libc::c_char)) });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_37)) == (2)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut else_runs_41: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_43() {
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41)).prefix_inc();
    }
}
pub unsafe fn test_44() {
    (unsafe { LifetimeTracked::reset() });
    (unsafe { g_43() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut else_runs_41)) == (1)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)) == (0)));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)) == (0)));
}
pub static mut g_calls_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn g_46() {
    {}
    (*std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45)).prefix_inc();
}
pub unsafe fn test_47() {
    (unsafe { g_46() });
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut g_calls_45)) == (1)));
}
pub static mut x1_48: std::cell::LazyCell<*mut p13_pointer_to_incomplete_class_X> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut x2_49: std::cell::LazyCell<*mut p13_pointer_to_incomplete_class_X> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn identity_50(
    mut p: *mut p13_pointer_to_incomplete_class_X,
) -> *mut p13_pointer_to_incomplete_class_X {
    return p;
}
pub unsafe fn test_51() {
    assert!((*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48)).is_null());
    assert!(
        ((unsafe { identity_50((*std::cell::LazyCell::force_mut(&mut *&raw mut x2_49)),) })
            == (*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48)))
    );
    let mut pp: *mut *mut p13_pointer_to_incomplete_class_X =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut x1_48))
            as *mut *mut p13_pointer_to_incomplete_class_X);
    assert!((*pp).is_null());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    (unsafe { test_5() });
    (unsafe { test_6() });
    (unsafe { test_7() });
    (unsafe { test_9() });
    (unsafe { test_11() });
    (unsafe { test_13() });
    (unsafe { test_14() });
    (unsafe { test_15() });
    (unsafe { test_16() });
    (unsafe { test_17() });
    (unsafe { test_19() });
    (unsafe { test_20() });
    (unsafe { test_22() });
    (unsafe { test_23() });
    (unsafe { test_26() });
    (unsafe { test_28() });
    (unsafe { test_31() });
    (unsafe { test_33() });
    (unsafe { test_36() });
    (unsafe { test_40() });
    (unsafe { test_44() });
    (unsafe { test_47() });
    (unsafe { test_51() });
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct p13_pointer_to_incomplete_class_X;
unsafe impl p4_1_pure_virtual_without_definition_HasPureVirtual
    for p4_1_pure_virtual_without_definition_OverridesPureVirtual
{
    unsafe fn f(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)).prefix_inc();
    }
}
impl DestructibleUnsafe for p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    unsafe fn destroy(&mut self) {
        unreachable!(
            "p9_destructor_not_potentially_invoked_HasUndefinedDestructor::destroy is never defined"
        )
    }
}
impl CopyConstructibleUnsafe for p9_unused_copy_constructor_HasUndefinedCopyCtor {
    unsafe fn copy_constructor(&mut self, _: *const Self) {
        unreachable!(
            "p9_unused_copy_constructor_HasUndefinedCopyCtor::copy_constructor is never defined"
        )
    }
}
impl CopyAssignableUnsafe for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    unsafe fn copy_assign(&mut self, _: *const Self) -> *mut Self {
        unreachable!(
            "p9_unused_implicit_assignment_HasUndefinedCopyAssignment::copy_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const copyCount_0);
    std::cell::LazyCell::force(&*&raw const ctorCount_1);
    std::cell::LazyCell::force(&*&raw const copyCount_2);
    std::cell::LazyCell::force(&*&raw const dtorCount_3);
    std::cell::LazyCell::force(&*&raw const useCount_4);
    std::cell::LazyCell::force(&*&raw const left_8);
    std::cell::LazyCell::force(&*&raw const derived_calls_10);
    std::cell::LazyCell::force(&*&raw const global_12);
    std::cell::LazyCell::force(&*&raw const copies_18);
    std::cell::LazyCell::force(&*&raw const noisy_calls_24);
    std::cell::LazyCell::force(&*&raw const t_ctors_27);
    std::cell::LazyCell::force(&*&raw const ctor_calls_29);
    std::cell::LazyCell::force(&*&raw const m_ctors_32);
    std::cell::LazyCell::force(&*&raw const else_runs_34);
    std::cell::LazyCell::force(&*&raw const else_runs_37);
    std::cell::LazyCell::force(&*&raw const else_runs_41);
    std::cell::LazyCell::force(&*&raw const g_calls_45);
    std::cell::LazyCell::force(&*&raw const x1_48);
    std::cell::LazyCell::force(&*&raw const x2_49);
}
