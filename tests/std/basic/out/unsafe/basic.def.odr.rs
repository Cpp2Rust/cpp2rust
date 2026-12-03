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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
pub struct HasConstexprCtor {
    pub m: i32,
}
impl HasConstexprCtor {
    pub unsafe fn reset() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)) = 0;
    }
}
impl ConstructibleFromUnsafe<(i32,)> for HasConstexprCtor {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).m).write(v);
    }
}
impl ConvertibleToUnsafe<HasConstexprCtor> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)> for HasConstexprCtor {
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (copy_constructed_unsafe(src.as_const_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<HasConstexprCtor> for LvalueRefUnsafe<Const<i32>> {}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)> for HasConstexprCtor {
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                this,
                (move_constructed_unsafe(src.as_ptr()),),
            )
        }
    }
}
impl ConvertibleToUnsafe<HasConstexprCtor> for RvalueRefUnsafe<i32> {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for HasConstexprCtor {
    unsafe fn constructor(this: *mut Self, (o,): (LvalueRefUnsafe<Const<HasConstexprCtor>>,)) {
        let o = (o.as_ptr() as *const HasConstexprCtor);
        (&raw mut (*this).m).write((*o).m);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_0)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for HasConstexprCtor {}
impl ConvertibleToUnsafe<HasConstexprCtor> for LvalueRefUnsafe<Const<HasConstexprCtor>> {}
pub static mut ctorCount_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut copyCount_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut dtorCount_3: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut useCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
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
    pub unsafe fn use_(this: *const Self) {
        (*(&raw const (*this).uses).cast_mut()).prefix_inc();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut useCount_4)).prefix_inc();
    }
}
impl ConstructibleFromUnsafe<()> for LifetimeTracked {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctorCount_1)).prefix_inc();
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)> for LifetimeTracked {
    unsafe fn constructor(this: *mut Self, (_a0,): (LvalueRefUnsafe<Const<LifetimeTracked>>,)) {
        let _a0 = (_a0.as_ptr() as *const LifetimeTracked);
        (&raw mut (*this).uses).write(0);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copyCount_2)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for LifetimeTracked {}
impl ConvertibleToUnsafe<LifetimeTracked> for LvalueRefUnsafe<Const<LifetimeTracked>> {}
impl DestructibleUnsafe for LifetimeTracked {
    unsafe fn destroy(this: *mut Self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut dtorCount_3)).prefix_inc();
    }
}
pub unsafe fn test_5() {
    (unsafe { HasConstexprCtor::reset() });
    let arr: [HasConstexprCtor; 2] = [
        {
            let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
            <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (3,));
            __v
        },
        {
            let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
            <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(&raw mut __v, (4,));
            __v
        },
    ];
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return [
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __v,
                        (3,),
                    );
                    __v
                },
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __v,
                        (4,),
                    );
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
    object_unsafe!(k, HasConstexprCtor, (i32,), (5,));
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return {
                let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                    &raw mut __v,
                    (5,),
                );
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
    object_unsafe!(k1, HasConstexprCtor, (i32,), (7,));
    object_unsafe!(k2, HasConstexprCtor, (i32,), (9,));
    let mut f: FnPtr<fn(bool) -> i32> = FnPtr::<fn(bool) -> i32>::new(|mut b: bool| -> i32 {
        unsafe {
            return (if b {
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __v,
                        (7,),
                    );
                    __v
                }
            } else {
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __v,
                        (9,),
                    );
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
    object_unsafe!(k, HasConstexprCtor, (i32,), (5,));
    let mut f: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(|| -> i32 {
        unsafe {
            return {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut left_8)).prefix_inc();
                {
                    let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                    <HasConstexprCtor as ConstructibleFromUnsafe<(i32,)>>::constructor(
                        &raw mut __v,
                        (5,),
                    );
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
    DefaultInitializableUnsafe,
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
                <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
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
            LifetimeTracked::use_(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_12)),
            )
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
    object_unsafe!(t, LifetimeTracked);
    let r: *mut LifetimeTracked = &mut t;
    let mut f: FnPtr<fn()> = lambda_unsafe!(
        {
            let r: LifetimeTracked = {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                <LifetimeTracked as ConstructibleFromUnsafe<(
                    LvalueRefUnsafe<Const<LifetimeTracked>>,
                )>>::constructor(&raw mut __v, (LvalueRefUnsafe::bind(r),));
                __v
            };
        },
        || {
            (unsafe { LifetimeTracked::use_(&raw const r) });
        }
    );
    let _dtor_f = std::mem::DropGuard::new(&raw mut f, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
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
    object_unsafe!(k, HasConstexprCtor, (i32,), (5,));
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let k: HasConstexprCtor = {
                let mut __v: HasConstexprCtor = <HasConstexprCtor>::zero_init();
                <HasConstexprCtor as ConstructibleFromUnsafe<(
                    LvalueRefUnsafe<Const<HasConstexprCtor>>,
                )>>::constructor(&raw mut __v, (LvalueRefUnsafe::bind(&k),));
                __v
            };
        },
        || -> i32 {
            object_unsafe!(
                c,
                HasConstexprCtor = <LvalueRefUnsafe<Const<HasConstexprCtor>>>::bind(&k)
            );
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
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
    Default,
)]
#[memberwise(copy_assign)]
pub struct p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    pub value: i32,
    pub scratch: i32,
}
impl ConstructibleFromUnsafe<(i32,)> for p5_2_mutable_subobject_is_odr_used_HasMutableMember {
    unsafe fn constructor(this: *mut Self, (mut v,): (i32,)) {
        (&raw mut (*this).value).write(v);
        (&raw mut (*this).scratch).write(0);
    }
}
impl ConvertibleToUnsafe<p5_2_mutable_subobject_is_odr_used_HasMutableMember> for i32 {}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<i32>>,)>
    for p5_2_mutable_subobject_is_odr_used_HasMutableMember
{
    unsafe fn constructor(this: *mut Self, (src,): (LvalueRefUnsafe<Const<i32>>,)) {
        unsafe {
            <p5_2_mutable_subobject_is_odr_used_HasMutableMember as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(this, (copy_constructed_unsafe(src.as_const_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p5_2_mutable_subobject_is_odr_used_HasMutableMember>
    for LvalueRefUnsafe<Const<i32>>
{
}
impl ConstructibleFromUnsafe<(RvalueRefUnsafe<i32>,)>
    for p5_2_mutable_subobject_is_odr_used_HasMutableMember
{
    unsafe fn constructor(this: *mut Self, (src,): (RvalueRefUnsafe<i32>,)) {
        unsafe {
            <p5_2_mutable_subobject_is_odr_used_HasMutableMember as ConstructibleFromUnsafe<(
                i32,
            )>>::constructor(this, (move_constructed_unsafe(src.as_ptr()),))
        }
    }
}
impl ConvertibleToUnsafe<p5_2_mutable_subobject_is_odr_used_HasMutableMember>
    for RvalueRefUnsafe<i32>
{
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for p5_2_mutable_subobject_is_odr_used_HasMutableMember
{
    unsafe fn constructor(
        this: *mut Self,
        (o,): (LvalueRefUnsafe<Const<p5_2_mutable_subobject_is_odr_used_HasMutableMember>>,),
    ) {
        let o = (o.as_ptr() as *const p5_2_mutable_subobject_is_odr_used_HasMutableMember);
        (&raw mut (*this).value).write((*o).value);
        (&raw mut (*this).scratch).write((*o).scratch);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut copies_18)).prefix_inc();
    }
}
impl CopyConstructibleUnsafe for p5_2_mutable_subobject_is_odr_used_HasMutableMember {}
impl ConvertibleToUnsafe<p5_2_mutable_subobject_is_odr_used_HasMutableMember>
    for LvalueRefUnsafe<Const<p5_2_mutable_subobject_is_odr_used_HasMutableMember>>
{
}
pub unsafe fn test_19() {
    object_unsafe!(
        k,
        p5_2_mutable_subobject_is_odr_used_HasMutableMember,
        (i32,),
        (5,)
    );
    let mut f: FnPtr<fn() -> i32> = lambda_unsafe!(
        {
            let k: p5_2_mutable_subobject_is_odr_used_HasMutableMember = {
                let mut __v: p5_2_mutable_subobject_is_odr_used_HasMutableMember =
                    <p5_2_mutable_subobject_is_odr_used_HasMutableMember>::zero_init();
                <p5_2_mutable_subobject_is_odr_used_HasMutableMember as ConstructibleFromUnsafe<
                    (LvalueRefUnsafe<Const<p5_2_mutable_subobject_is_odr_used_HasMutableMember>>,),
                >>::constructor(&raw mut __v, (LvalueRefUnsafe::bind(&k),));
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
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    #[destroy]
    pub a: LifetimeTracked,
    #[destroy]
    pub b: LifetimeTracked,
}
impl ConstructibleFromUnsafe<()> for p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).a, ());
        <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).b, ());
    }
}
pub unsafe fn test_20() {
    (unsafe { LifetimeTracked::reset() });
    let mut p: p6_unevaluated_binding_needs_no_capture_HasTwoMembers =
        p6_unevaluated_binding_needs_no_capture_HasTwoMembers {
            a: {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            },
            b: {
                let mut __v: LifetimeTracked = <LifetimeTracked>::zero_init();
                <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ());
                __v
            },
        };
    let _dtor_p = std::mem::DropGuard::new(&raw mut p, |__p| unsafe {
        DestructibleUnsafe::destroy(__p)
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
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct p7_member_access_captures_this_HasMemberUsedInLambda {
    #[destroy]
    pub x: LifetimeTracked,
    pub n: i32,
}
impl p7_member_access_captures_this_HasMemberUsedInLambda {
    pub unsafe fn makeLambda(this: *mut Self) -> FnPtr<fn() -> i32> {
        return lambda_unsafe!(
            {
                let this_: *mut p7_member_access_captures_this_HasMemberUsedInLambda = this;
            },
            || -> i32 {
                (unsafe { LifetimeTracked::use_(&raw const (*this_).x) });
                return (*this_).n;
            }
        );
    }
}
impl ConstructibleFromUnsafe<()> for p7_member_access_captures_this_HasMemberUsedInLambda {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).x, ());
        (&raw mut (*this).n).write(1);
    }
}
pub unsafe fn test_22() {
    (unsafe { LifetimeTracked::reset() });
    object_unsafe!(c, p7_member_access_captures_this_HasMemberUsedInLambda);
    let mut f: FnPtr<fn() -> i32> =
        (unsafe { p7_member_access_captures_this_HasMemberUsedInLambda::makeLambda(&raw mut c) });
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
    FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, MemberwiseUnsafe, SwappableUnsafe,
)]
#[memberwise(copy_constructor, move_constructor, move_assign, copy_assign)]
pub struct p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    #[destroy]
    pub x: LifetimeTracked,
}
impl p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    pub unsafe fn sizer(this: *mut Self) -> FnPtr<fn() -> usize> {
        return FnPtr::<fn() -> usize>::new(|| -> usize {
            unsafe {
                return ::std::mem::size_of::<LifetimeTracked>();
            }
        });
    }
}
impl ConstructibleFromUnsafe<()> for p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda {
    unsafe fn constructor(this: *mut Self, _: ()) {
        <LifetimeTracked as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).x, ());
    }
}
pub unsafe fn test_23() {
    (unsafe { LifetimeTracked::reset() });
    object_unsafe!(
        c,
        p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda
    );
    let mut f: FnPtr<fn() -> usize> =
        (unsafe { p7_unevaluated_this_needs_no_capture_HasMemberUsedInLambda::sizer(&raw mut c) });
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
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct p9_destructor_not_potentially_invoked_HasUndefinedDestructor {}
impl ConstructibleFromUnsafe<()> for p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)).prefix_inc();
    }
}
pub unsafe fn test_28() {
    let mut p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor = {
        let __p: *mut p9_destructor_not_potentially_invoked_HasUndefinedDestructor = Box::leak(
            Box::new(<p9_destructor_not_potentially_invoked_HasUndefinedDestructor>::zero_init()),
        );
        <p9_destructor_not_potentially_invoked_HasUndefinedDestructor as ConstructibleFromUnsafe<
            (),
        >>::constructor(__p, ());
        __p
    };
    assert!(!((p).is_null()));
    assert!(((*std::cell::LazyCell::force_mut(&mut *&raw mut t_ctors_27)) == (1)));
}
pub static mut ctor_calls_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
#[repr(C)]
#[derive(
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    MoveConstructibleUnsafe,
    MoveAssignableUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct p9_unused_copy_constructor_HasUndefinedCopyCtor {
    pub value: i32,
}
impl ConstructibleFromUnsafe<()> for p9_unused_copy_constructor_HasUndefinedCopyCtor {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (&raw mut (*this).value).write(3);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ctor_calls_29)).prefix_inc();
    }
}
impl Default for p9_unused_copy_constructor_HasUndefinedCopyCtor {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_unused_copy_constructor_HasUndefinedCopyCtor =
                    <p9_unused_copy_constructor_HasUndefinedCopyCtor>::zero_init();
                <p9_unused_copy_constructor_HasUndefinedCopyCtor as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ()) ;
                __v
            }
        }
    }
}
pub unsafe fn read_30(object: *const p9_unused_copy_constructor_HasUndefinedCopyCtor) -> i32 {
    return (*object).value;
}
pub unsafe fn test_31() {
    object_unsafe!(a, p9_unused_copy_constructor_HasUndefinedCopyCtor);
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
    MovableUnsafe,
)]
pub struct p9_unused_implicit_assignment_HasUndefinedCopyAssignment {}
impl ConstructibleFromUnsafe<()> for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    unsafe fn constructor(this: *mut Self, _: ()) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut m_ctors_32)).prefix_inc();
    }
}
impl Default for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: p9_unused_implicit_assignment_HasUndefinedCopyAssignment =
                    <p9_unused_implicit_assignment_HasUndefinedCopyAssignment>::zero_init();
                <p9_unused_implicit_assignment_HasUndefinedCopyAssignment as ConstructibleFromUnsafe<()>>::constructor(&raw mut __v, ()) ;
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
impl ConstructibleFromUnsafe<()>
    for p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment
{
    unsafe fn constructor(this: *mut Self, _: ()) {
        <p9_unused_implicit_assignment_HasUndefinedCopyAssignment as ConstructibleFromUnsafe<()>>::constructor(&raw mut (*this).m, ()) ;
    }
}
pub unsafe fn test_33() {
    object_unsafe!(
        a,
        p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment
    );
    object_unsafe!(
        b,
        p9_unused_implicit_assignment_HasMemberWithUndefinedCopyAssignment
    );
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
impl DestructibleUnsafe for p9_destructor_not_potentially_invoked_HasUndefinedDestructor {
    unsafe fn destroy(this: *mut Self) {
        unreachable!(
            "p9_destructor_not_potentially_invoked_HasUndefinedDestructor::destroy is never defined"
        )
    }
}
impl ConstructibleFromUnsafe<(LvalueRefUnsafe<Const<Self>>,)>
    for p9_unused_copy_constructor_HasUndefinedCopyCtor
{
    unsafe fn constructor(this: *mut Self, _: (LvalueRefUnsafe<Const<Self>>,)) {
        unreachable!(
            "p9_unused_copy_constructor_HasUndefinedCopyCtor::copy_constructor is never defined"
        )
    }
}
impl CopyConstructibleUnsafe for p9_unused_copy_constructor_HasUndefinedCopyCtor {}
impl CopyAssignableUnsafe for p9_unused_implicit_assignment_HasUndefinedCopyAssignment {
    unsafe fn copy_assign(this: *mut Self, _: LvalueRefUnsafe<Const<Self>>) -> *mut Self {
        unreachable!(
            "p9_unused_implicit_assignment_HasUndefinedCopyAssignment::copy_assign is never defined"
        )
    }
}
unsafe impl p4_1_pure_virtual_without_definition_HasPureVirtual
    for p4_1_pure_virtual_without_definition_OverridesPureVirtual
{
    unsafe fn f(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut derived_calls_10)).prefix_inc();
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
